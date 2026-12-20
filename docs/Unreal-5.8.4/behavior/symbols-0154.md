# Записи 153001–154000

[По модулям](README.md) · [Предыдущий том](symbols-0153.md) · [Следующий том](symbols-0155.md)

<a id="sym-153001"></a>

## FPerforceSourceControlRevision::Get

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 39 · function

```
bool FPerforceSourceControlRevision::Get(FString & InOutFilename,FPerforceConnection & Connection) const
```

AST · строки 39–101

```
41 Если (!Connection.IsValidConnection())
43   Возвращает false
46 Объявляет — FP4RecordSet Records;
47 Объявляет — bool bConnectionDropped;
48 Объявляет — FSourceControlResultInfo ResultInfo;
49 Объявляет — TArray<FString> Parameters;
52 Вызывает Parameters.Add(TEXT("-q"))
55 Объявляет — FString RevString;
56 Объявляет — FString RevParam;
58 Если (bIsShelve)
60   Записывает в RevString значение FString::Printf(TEXT("%d"), ChangelistNumber)
61   Записывает в RevParam значение TEXT("@=") + RevString
63 Иначе
65   Записывает в RevString значение (RevisionNumber < 0) ? TEXT("head") : FString::Printf(TEXT("%d"), RevisionNumber)
66   Записывает в RevParam значение TEXT("#") + RevString
69 Объявляет — FString AbsoluteFileName;
70 Если (InOutFilename.Len() > 0)
72   Записывает в AbsoluteFileName значение InOutFilename
74 Иначе
76   Объявляет — const FString File = FString::Printf(TEXT("%s-Rev-%s-"), *FPaths::GetBaseFilename(FileName), *RevString);
77   Объявляет — const FString Extension = TEXT(".") + FPaths::GetExtension(FileName);
78   Объявляет — const FString TempFileName = FPaths::CreateTempFilename(*FPaths::DiffDir(), *File, *Extension);
79   Записывает в AbsoluteFileName значение FPaths::ConvertRelativePathToFull(TempFileName)
83 Вызывает Parameters.Add(FString("-o") + AbsoluteFileName)
84 Вызывает Parameters.Add(FileName + RevParam)
86 Объявляет — const bool bCmdResult = Connection.RunCommand(TEXT("print"), Parameters, Records, ResultInfo, FOnIsCancelled(), bConnectionDropped);
87 Если (bCmdResult)
89   Записывает в InOutFilename значение AbsoluteFileName
90   Возвращает true
92 Иначе
94   Перебор — for (const FText& ErrorMsg : ResultInfo.ErrorMessages)
96     Вызывает FTSMessageLog("SourceControl").Error(FText::Format(LOCTEXT("PerforceSourceControlRevisionGetErrorFormat", "FPerforceSourceControlRevision::Get print Error: {0}"), ErrorMsg))
99   Возвращает false
```

<a id="sym-153002"></a>

## GetUserFromChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 109 · function

```
FString GetUserFromChangelist(int32 ChangeNumber,FPerforceConnection & InConnection)
```

AST · строки 109–136

```
111 Объявляет — FP4RecordSet Records;
112 Объявляет — bool bConnectionDropped;
113 Объявляет — FSourceControlResultInfo ResultInfo;
114 Объявляет — TArray<FString> Parameters;
117 Вызывает Parameters.Add(TEXT("-s"))
118 Вызывает Parameters.Add(FString::Printf(TEXT("%d"), ChangeNumber))
120 Если (InConnection.RunCommand(TEXT("describe"), Parameters, Records, ResultInfo, FOnIsCancelled(), bConnectionDropped))
122   Если (Records.Num() > 0)
124     Возвращает Records[0].FindRef( TEXT("user") )
127 Иначе
129   Перебор — for (const FText& ErrorMsg : ResultInfo.ErrorMessages)
131     Вызывает FMessageLog("SourceControl").Error(FText::Format(LOCTEXT("GetUserFromChangelistErrorFormat", "GetUserFromChangelist Error: {0}"), ErrorMsg))
135 Возвращает FString()
```

<a id="sym-153003"></a>

## ParseAnnotationResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 144 · function

```
void ParseAnnotationResults(const FP4RecordSet & Records,TArray<FAnnotationLine> & OutLines,FPerforceConnection & InConnection)
```

AST · строки 144–171

```
146 Объявляет — TMap<int, FString> Users;
147 Цикл — for( int RecordIndex = 0; RecordIndex < Records.Num(); RecordIndex++ )
149   Объявляет — TMap<FString, FString> Tags = Records[RecordIndex];
151   Объявляет — FString ChangeNumberString = Tags.FindRef( TEXT( "lower" ) );
152   Если (ChangeNumberString.Len() > 0)
154     Объявляет — FString Line = Tags.FindRef( TEXT( "data" ) ).Replace( TEXT( "\r" ), TEXT( "" ) ).Replace( TEXT( "\n" ), TEXT( "" ) );
157     Объявляет — int32 ChangeNumber = FCString::Atoi(*ChangeNumberString);
158     Объявляет — FString* FindUser = Users.Find( ChangeNumber );
159     Если ( FindUser == NULL )
161       Объявляет — FString User = GetUserFromChangelist( ChangeNumber, InConnection );
162       Вызывает Users.Add( ChangeNumber, User )
163       Вызывает OutLines.Add(FAnnotationLine(ChangeNumber, User, Line))
165     Иначе
167       Вызывает OutLines.Add(FAnnotationLine(ChangeNumber, *FindUser, Line))
```

<a id="sym-153004"></a>

## FPerforceSourceControlRevision::GetAnnotated

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 173 · function

```
bool FPerforceSourceControlRevision::GetAnnotated(TArray<FAnnotationLine> & OutLines) const
```

AST · строки 173–207

```
175 Объявляет — bool bCommandOK = false;
177 Объявляет — FScopedPerforceConnection ScopedConnection(EConcurrency::Synchronous, GetSCCProvider());
178 Если (ScopedConnection.IsValid())
180   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
181   Объявляет — FP4RecordSet Records;
182   Объявляет — bool bConnectionDropped;
183   Объявляет — FSourceControlResultInfo ResultInfo;
184   Объявляет — TArray<FString> Parameters;
186   Вызывает Parameters.Add(TEXT("-q"))
187   Вызывает Parameters.Add(TEXT("-c"))
188   Вызывает Parameters.Add(TEXT("-I"))
190   Объявляет — const FString RevString = (RevisionNumber < 0) ? TEXT("head") : FString::Printf(TEXT("%d"), RevisionNumber);
191   Вызывает Parameters.Add(FileName + TEXT("#") + RevString)
193   Записывает в bCommandOK значение Connection.RunCommand(TEXT("annotate"), Parameters, Records, ResultInfo, FOnIsCancelled(), bConnectionDropped)
194   Если (bCommandOK)
196     Вызывает ParseAnnotationResults(Records, OutLines, Connection)
198   Иначе
200     Перебор — for (const FText& ErrorMsg : ResultInfo.ErrorMessages)
202       Вызывает FMessageLog("SourceControl").Error(FText::Format(LOCTEXT("GetAnnotatedErrorFormat", "GetAnnotated Error: {0}"), ErrorMsg))
206 Возвращает bCommandOK
```

<a id="sym-153005"></a>

## FPerforceSourceControlRevision::GetAnnotated

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 209 · function

```
bool FPerforceSourceControlRevision::GetAnnotated(FString & InOutFilename) const
```

AST · строки 209–248

```
211 Объявляет — TArray<FAnnotationLine> Lines;
212 Если (GetAnnotated(Lines))
214   Объявляет — FString FileBuffer;
215   Цикл — for(auto Iter(Lines.CreateConstIterator()); Iter; Iter++)
217     Обновляет FileBuffer операцией += с FString::Printf( TEXT( "%8d %20s:\t%s\r\n" ), Iter->ChangeNumber, *Iter->UserName, *Iter->Line )
221   Объявляет — FString AbsoluteFileName;
222   Если (InOutFilename.Len() > 0)
224     Записывает в AbsoluteFileName значение InOutFilename
226   Иначе
228     Объявляет — const FString RevString = (RevisionNumber < 0) ? TEXT("head") : FString::Printf(TEXT("%d"), RevisionNumber);
229     Объявляет — const FString AnnotatedName = FString::Printf(TEXT("Annotated-%s-Rev-%s-"), *FPaths::GetBaseFilename(FileName), *RevString);
230     Объявляет — const FString Extension = TEXT(".") + FPaths::GetExtension(FileName);
231     Объявляет — const FString TempFileName = FPaths::CreateTempFilename(*FPaths::DiffDir(), *AnnotatedName, *Extension);
232     Записывает в AbsoluteFileName значение FPaths::ConvertRelativePathToFull(TempFileName)
235   Если (!FFileHelper::SaveStringToFile(FileBuffer, *AbsoluteFileName, FFileHelper::EEncodingOptions::ForceAnsi))
237     Объявляет — FFormatNamedArguments Arguments;
238     Вызывает Arguments.Add( TEXT("Filename"), FText::FromString(AbsoluteFileName) )
239     Вызывает FMessageLog("SourceControl").Error(FText::Format(LOCTEXT("FailedToWrite", "Failed to write to file: {Filename}"), Arguments))
240     Возвращает false
243   Записывает в InOutFilename значение AbsoluteFileName
244   Возвращает true
247 Возвращает false
```

<a id="sym-153006"></a>

## FPerforceSourceControlRevision::GetFilename

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 250 · function

```
const FString & FPerforceSourceControlRevision::GetFilename() const
```

Границы Ctags · строки 250–253

```
252 Возвращает FileName
```

<a id="sym-153007"></a>

## FPerforceSourceControlRevision::GetRevisionNumber

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 255 · function

```
int32 FPerforceSourceControlRevision::GetRevisionNumber() const
```

AST · строки 255–258

```
257 Возвращает RevisionNumber
```

<a id="sym-153008"></a>

## FPerforceSourceControlRevision::GetRevision

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 260 · function

```
const FString & FPerforceSourceControlRevision::GetRevision() const
```

Границы Ctags · строки 260–263

```
262 Возвращает Revision
```

<a id="sym-153009"></a>

## FPerforceSourceControlRevision::GetDescription

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 265 · function

```
const FString & FPerforceSourceControlRevision::GetDescription() const
```

Границы Ctags · строки 265–268

```
267 Возвращает Description
```

<a id="sym-153010"></a>

## FPerforceSourceControlRevision::GetUserName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 270 · function

```
const FString & FPerforceSourceControlRevision::GetUserName() const
```

Границы Ctags · строки 270–273

```
272 Возвращает UserName
```

<a id="sym-153011"></a>

## FPerforceSourceControlRevision::GetClientSpec

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 275 · function

```
const FString & FPerforceSourceControlRevision::GetClientSpec() const
```

Границы Ctags · строки 275–278

```
277 Возвращает ClientSpec
```

<a id="sym-153012"></a>

## FPerforceSourceControlRevision::GetAction

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 280 · function

```
const FString & FPerforceSourceControlRevision::GetAction() const
```

Границы Ctags · строки 280–283

```
282 Возвращает Action
```

<a id="sym-153013"></a>

## FPerforceSourceControlRevision::GetBranchSource

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 285 · function

```
TSharedPtr<ISourceControlRevision,ESPMode::ThreadSafe> FPerforceSourceControlRevision::GetBranchSource() const
```

AST · строки 285–288

```
287 Возвращает BranchSource
```

<a id="sym-153014"></a>

## FPerforceSourceControlRevision::GetDate

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 290 · function

```
const FDateTime & FPerforceSourceControlRevision::GetDate() const
```

Границы Ctags · строки 290–293

```
292 Возвращает Date
```

<a id="sym-153015"></a>

## FPerforceSourceControlRevision::GetCheckInIdentifier

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 295 · function

```
int32 FPerforceSourceControlRevision::GetCheckInIdentifier() const
```

AST · строки 295–298

```
297 Возвращает ChangelistNumber
```

<a id="sym-153016"></a>

## FPerforceSourceControlRevision::GetFileSize

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 300 · function

```
int32 FPerforceSourceControlRevision::GetFileSize() const
```

AST · строки 300–303

```
302 Возвращает FileSize
```

<a id="sym-153017"></a>

## FPerforceSourceControlRevision::FPerforceSourceControlRevision

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 16 · prototype

```
FPerforceSourceControlRevision::FPerforceSourceControlRevision(FPerforceSourceControlProvider & InSCCProvider)
```

[Разбор связанной реализации](symbols-0153.md#sym-152999)

<a id="sym-153018"></a>

## FPerforceSourceControlRevision::~FPerforceSourceControlRevision

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 17 · prototype

```
FPerforceSourceControlRevision::~FPerforceSourceControlRevision()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153019"></a>

## FPerforceSourceControlRevision::Get

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 19 · prototype

```
bool FPerforceSourceControlRevision::Get(FString & InOutFilename,FPerforceConnection & InConnection) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153001)

<a id="sym-153020"></a>

## FPerforceSourceControlRevision::Get

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 22 · prototype

```
bool FPerforceSourceControlRevision::Get(FString & InOutFilename,EConcurrency::Type InConcurrency=EConcurrency::Synchronous) const
```

[Разбор связанной реализации](symbols-0153.md#sym-153000)

Комментарий исходника

```
ISourceControlRevision interface
```

<a id="sym-153021"></a>

## FPerforceSourceControlRevision::GetAnnotated

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 23 · prototype

```
bool FPerforceSourceControlRevision::GetAnnotated(TArray<FAnnotationLine> & OutLines) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153004)

<a id="sym-153022"></a>

## FPerforceSourceControlRevision::GetAnnotated

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 24 · prototype

```
bool FPerforceSourceControlRevision::GetAnnotated(FString & InOutFilename) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153005)

<a id="sym-153023"></a>

## FPerforceSourceControlRevision::GetFilename

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 25 · prototype

```
const FString & FPerforceSourceControlRevision::GetFilename() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153006)

<a id="sym-153024"></a>

## FPerforceSourceControlRevision::GetRevisionNumber

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 26 · prototype

```
int32 FPerforceSourceControlRevision::GetRevisionNumber() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153007)

<a id="sym-153025"></a>

## FPerforceSourceControlRevision::GetRevision

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 27 · prototype

```
const FString & FPerforceSourceControlRevision::GetRevision() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153008)

<a id="sym-153026"></a>

## FPerforceSourceControlRevision::GetDescription

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 28 · prototype

```
const FString & FPerforceSourceControlRevision::GetDescription() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153009)

<a id="sym-153027"></a>

## FPerforceSourceControlRevision::GetUserName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 29 · prototype

```
const FString & FPerforceSourceControlRevision::GetUserName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153010)

<a id="sym-153028"></a>

## FPerforceSourceControlRevision::GetClientSpec

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 30 · prototype

```
const FString & FPerforceSourceControlRevision::GetClientSpec() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153011)

<a id="sym-153029"></a>

## FPerforceSourceControlRevision::GetAction

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 31 · prototype

```
const FString & FPerforceSourceControlRevision::GetAction() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153012)

<a id="sym-153030"></a>

## FPerforceSourceControlRevision::GetBranchSource

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 32 · prototype

```
TSharedPtr<ISourceControlRevision,ESPMode::ThreadSafe> FPerforceSourceControlRevision::GetBranchSource() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153013)

<a id="sym-153031"></a>

## FPerforceSourceControlRevision::GetDate

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 33 · prototype

```
const FDateTime & FPerforceSourceControlRevision::GetDate() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153014)

<a id="sym-153032"></a>

## FPerforceSourceControlRevision::GetCheckInIdentifier

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 34 · prototype

```
int32 FPerforceSourceControlRevision::GetCheckInIdentifier() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153015)

<a id="sym-153033"></a>

## FPerforceSourceControlRevision::GetFileSize

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 35 · prototype

```
int32 FPerforceSourceControlRevision::GetFileSize() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153016)

<a id="sym-153034"></a>

## FPerforceSourceControlRevision::GetSCCProvider

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.h, строка 77 · function

```
FPerforceSourceControlProvider & FPerforceSourceControlRevision::GetSCCProvider() const
```

Границы Ctags · строки 77–80

```
79 Возвращает SCCProvider
```

<a id="sym-153035"></a>

## FPerforceSourceControlSettings::FPerforceSourceControlSettings

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 13 · function

```
FPerforceSourceControlSettings::FPerforceSourceControlSettings(const FPerforceSourceControlProvider & InSCCProvider,const FStringView & OwnerName)
```

AST · строки 13–26

```
14 Инициализирует — : SCCProvider(InSCCProvider) , bCanSaveToIniFile(true) , bCanLoadFromIniFile(true)
18 Если (OwnerName.IsEmpty())
20   Записывает в SettingsSection значение TEXT("PerforceSourceControl.PerforceSourceControlSettings")
22 Иначе
24   Записывает в SettingsSection значение WriteToString<128>(TEXT("PerforceSourceControl."), OwnerName, TEXT("Settings"))
```

<a id="sym-153036"></a>

## FPerforceSourceControlSettings::GetPort

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 28 · function

```
const FString & FPerforceSourceControlSettings::GetPort() const
```

Границы Ctags · строки 28–32

```
30 Объявляет — FScopeLock ScopeLock(&CriticalSection);
31 Возвращает ConnectionInfo.Port
```

<a id="sym-153037"></a>

## FPerforceSourceControlSettings::SetPort

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 34 · function

```
void FPerforceSourceControlSettings::SetPort(const FString & InString)
```

AST · строки 34–38

```
36 Объявляет — FScopeLock ScopeLock(&CriticalSection);
37 Записывает в ConnectionInfo.Port значение InString
```

<a id="sym-153038"></a>

## FPerforceSourceControlSettings::GetUserName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 40 · function

```
const FString & FPerforceSourceControlSettings::GetUserName() const
```

Границы Ctags · строки 40–44

```
42 Объявляет — FScopeLock ScopeLock(&CriticalSection);
43 Возвращает ConnectionInfo.UserName
```

<a id="sym-153039"></a>

## FPerforceSourceControlSettings::SetUserName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 46 · function

```
void FPerforceSourceControlSettings::SetUserName(const FString & InString)
```

AST · строки 46–50

```
48 Объявляет — FScopeLock ScopeLock(&CriticalSection);
49 Записывает в ConnectionInfo.UserName значение InString
```

<a id="sym-153040"></a>

## FPerforceSourceControlSettings::GetWorkspace

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 52 · function

```
const FString & FPerforceSourceControlSettings::GetWorkspace() const
```

Границы Ctags · строки 52–56

```
54 Объявляет — FScopeLock ScopeLock(&CriticalSection);
55 Возвращает ConnectionInfo.Workspace
```

<a id="sym-153041"></a>

## FPerforceSourceControlSettings::SetWorkspace

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 58 · function

```
void FPerforceSourceControlSettings::SetWorkspace(const FString & InString)
```

AST · строки 58–62

```
60 Объявляет — FScopeLock ScopeLock(&CriticalSection);
61 Записывает в ConnectionInfo.Workspace значение InString
```

<a id="sym-153042"></a>

## FPerforceSourceControlSettings::GetHostOverride

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 64 · function

```
const FString & FPerforceSourceControlSettings::GetHostOverride() const
```

Границы Ctags · строки 64–68

```
66 Объявляет — FScopeLock ScopeLock(&CriticalSection);
67 Возвращает ConnectionInfo.HostOverride
```

<a id="sym-153043"></a>

## FPerforceSourceControlSettings::SetHostOverride

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 70 · function

```
void FPerforceSourceControlSettings::SetHostOverride(const FString & InString)
```

AST · строки 70–74

```
72 Объявляет — FScopeLock ScopeLock(&CriticalSection);
73 Записывает в ConnectionInfo.HostOverride значение InString
```

<a id="sym-153044"></a>

## FPerforceSourceControlSettings::GetChangelistNumber

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 76 · function

```
const FString & FPerforceSourceControlSettings::GetChangelistNumber() const
```

Границы Ctags · строки 76–80

```
78 Объявляет — FScopeLock ScopeLock(&CriticalSection);
79 Возвращает ConnectionInfo.ChangelistNumber
```

<a id="sym-153045"></a>

## FPerforceSourceControlSettings::SetChangelistNumber

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 82 · function

```
void FPerforceSourceControlSettings::SetChangelistNumber(const FString & InString)
```

AST · строки 82–86

```
84 Объявляет — FScopeLock ScopeLock(&CriticalSection);
85 Записывает в ConnectionInfo.ChangelistNumber значение InString
```

<a id="sym-153046"></a>

## FPerforceSourceControlSettings::GetUseP4Config

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 88 · function

```
bool FPerforceSourceControlSettings::GetUseP4Config() const
```

AST · строки 88–92

```
90 Объявляет — FScopeLock ScopeLock(&CriticalSection);
91 Возвращает ConnectionInfo.bUseP4Config
```

<a id="sym-153047"></a>

## FPerforceSourceControlSettings::SetUseP4Config

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 94 · function

```
void FPerforceSourceControlSettings::SetUseP4Config(bool bInUseP4Config)
```

AST · строки 94–102

```
96 Объявляет — FScopeLock ScopeLock(&CriticalSection);
97 Записывает в ConnectionInfo.bUseP4Config значение bInUseP4Config
98 Если (bInUseP4Config)
100   Вызывает ImportP4Config()
```

<a id="sym-153048"></a>

## FPerforceSourceControlSettings::ImportP4Config

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 104 · function

```
void FPerforceSourceControlSettings::ImportP4Config()
```

AST · строки 104–110

```
106 Объявляет — ClientApi TestP4;
107 Записывает в ConnectionInfo.Port значение ANSI_TO_TCHAR(TestP4.GetPort().Text())
108 Записывает в ConnectionInfo.UserName значение ANSI_TO_TCHAR(TestP4.GetUser().Text())
109 Записывает в ConnectionInfo.Workspace значение ANSI_TO_TCHAR(TestP4.GetClient().Text())
```

<a id="sym-153049"></a>

## FPerforceSourceControlSettings::SetAllowSave

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 112 · function

```
void FPerforceSourceControlSettings::SetAllowSave(bool bFlag)
```

Выполняет присваивание bCanSaveToIniFile из bFlag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–115

```
114 Записывает в bCanSaveToIniFile значение bFlag
```

<a id="sym-153050"></a>

## FPerforceSourceControlSettings::SetAllowLoad

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 117 · function

```
void FPerforceSourceControlSettings::SetAllowLoad(bool bFlag)
```

Выполняет присваивание bCanLoadFromIniFile из bFlag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в bCanLoadFromIniFile значение bFlag
```

<a id="sym-153051"></a>

## FPerforceSourceControlSettings::LoadSettings

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 122 · function

```
void FPerforceSourceControlSettings::LoadSettings()
```

AST · строки 122–148

```
124 Если (!bCanLoadFromIniFile)
126   Завершает вызов без значения
129 Объявляет — FScopeLock ScopeLock(&CriticalSection);
130 Объявляет — const FString& IniFile = SourceControlHelpers::GetSettingsIni();
132 Вызывает GConfig->GetBool(*SettingsSection, TEXT("UseP4Config"), ConnectionInfo.bUseP4Config, IniFile)
133 Если (ConnectionInfo.bUseP4Config)
135   Вызывает ImportP4Config()
137 Иначе
139   Если (!GConfig->GetString(*SettingsSection, TEXT("Port"), ConnectionInfo.Port, IniFile))
142     Вызывает GConfig->GetString(*SettingsSection, TEXT("Host"), ConnectionInfo.Port, IniFile)
144   Вызывает GConfig->GetString(*SettingsSection, TEXT("UserName"), ConnectionInfo.UserName, IniFile)
145   Вызывает GConfig->GetString(*SettingsSection, TEXT("Workspace"), ConnectionInfo.Workspace, IniFile)
147 Вызывает GConfig->GetString(*SettingsSection, TEXT("HostOverride"), ConnectionInfo.HostOverride, IniFile)
```

<a id="sym-153052"></a>

## FPerforceSourceControlSettings::SaveSettings

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 150 · function

```
void FPerforceSourceControlSettings::SaveSettings() const
```

AST · строки 150–178

```
152 Если (FApp::IsUnattended() || IsRunningCommandlet() || !bCanSaveToIniFile)
154   Завершает вызов без значения
157 Объявляет — FScopeLock ScopeLock(&CriticalSection);
158 Объявляет — const FString& IniFile = SourceControlHelpers::GetSettingsIni();
160 Вызывает GConfig->SetBool(*SettingsSection, TEXT("UseP4Config"), ConnectionInfo.bUseP4Config, IniFile)
162 Объявляет — auto AddOrRemoveKey = [this, &IniFile](const TCHAR* Key, const FString& Value) { if (!Value.IsEmpty()) { GConfig->SetString(*SettingsSection, Key, *Value, IniFile); } else { GConfig->RemoveKey(*SettingsSection, Key, IniFile); } };
174 Вызывает AddOrRemoveKey(TEXT("Port"), ConnectionInfo.Port)
175 Вызывает AddOrRemoveKey(TEXT("UserName"), ConnectionInfo.UserName)
176 Вызывает AddOrRemoveKey(TEXT("Workspace"), ConnectionInfo.Workspace)
177 Вызывает AddOrRemoveKey(TEXT("HostOverride"), ConnectionInfo.HostOverride)
```

<a id="sym-153053"></a>

## FPerforceSourceControlSettings::SaveSettings::__anondc78f84d0102

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 163 · function

```
FPerforceSourceControlSettings::SaveSettings::__anondc78f84d0102(const TCHAR* Key, const FString& Value)
```

Лямбда AST · строки 163–172

```
162 Захват лямбды — [this, &IniFile]
164 Если (!Value.IsEmpty())
166   Вызывает GConfig->SetString(*SettingsSection, Key, *Value, IniFile)
168 Иначе
170   Вызывает GConfig->RemoveKey(*SettingsSection, Key, IniFile)
```

<a id="sym-153054"></a>

## FPerforceSourceControlSettings::GetConnectionInfo

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.cpp, строка 180 · function

```
FPerforceConnectionInfo FPerforceSourceControlSettings::GetConnectionInfo() const
```

AST · строки 180–204

```
182 Объявляет — FPerforceConnectionInfo OutConnectionInfo;
184 Объявляет — FScopeLock ScopeLock(&CriticalSection);
185 Записывает в OutConnectionInfo значение ConnectionInfo
188 Ветка препроцессора — #if SOURCE_CONTROL_WITH_SLATE
190   Объявляет — const FString Password = SPerforceSourceControlSettings::GetPassword();
191   Ветка препроцессора — #else
192     Объявляет — const FString Password;
195 Если (!Password.IsEmpty())
197   Записывает в OutConnectionInfo.Password значение Password
201 Записывает в OutConnectionInfo.Ticket значение GetSCCProvider().GetTicket()
203 Возвращает OutConnectionInfo
```

<a id="sym-153055"></a>

## FPerforceSourceControlSettings::FPerforceSourceControlSettings

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 13 · prototype

```
FPerforceSourceControlSettings::FPerforceSourceControlSettings(const FPerforceSourceControlProvider & InSCCProvider,const FStringView & OwnerName)
```

[Разбор связанной реализации](symbols-0154.md#sym-153035)

<a id="sym-153056"></a>

## FPerforceSourceControlSettings::~FPerforceSourceControlSettings

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 14 · prototype

```
FPerforceSourceControlSettings::~FPerforceSourceControlSettings()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153057"></a>

## FPerforceSourceControlSettings::GetPort

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 17 · prototype

```
const FString & FPerforceSourceControlSettings::GetPort() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153036)

Комментарий исходника

```
Get the Perforce port
```

<a id="sym-153058"></a>

## FPerforceSourceControlSettings::SetPort

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 20 · prototype

```
void FPerforceSourceControlSettings::SetPort(const FString & InString)
```

[Разбор связанной реализации](symbols-0154.md#sym-153037)

Комментарий исходника

```
Set the Perforce port
```

<a id="sym-153059"></a>

## FPerforceSourceControlSettings::GetUserName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 23 · prototype

```
const FString & FPerforceSourceControlSettings::GetUserName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153038)

Комментарий исходника

```
Get the Perforce username
```

<a id="sym-153060"></a>

## FPerforceSourceControlSettings::SetUserName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 26 · prototype

```
void FPerforceSourceControlSettings::SetUserName(const FString & InString)
```

[Разбор связанной реализации](symbols-0154.md#sym-153039)

Комментарий исходника

```
Set the Perforce username
```

<a id="sym-153061"></a>

## FPerforceSourceControlSettings::GetWorkspace

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 29 · prototype

```
const FString & FPerforceSourceControlSettings::GetWorkspace() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153040)

Комментарий исходника

```
Get the Perforce workspace
```

<a id="sym-153062"></a>

## FPerforceSourceControlSettings::SetWorkspace

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 32 · prototype

```
void FPerforceSourceControlSettings::SetWorkspace(const FString & InString)
```

[Разбор связанной реализации](symbols-0154.md#sym-153041)

Комментарий исходника

```
Set the Perforce workspace
```

<a id="sym-153063"></a>

## FPerforceSourceControlSettings::GetHostOverride

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 35 · prototype

```
const FString & FPerforceSourceControlSettings::GetHostOverride() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153042)

Комментарий исходника

```
Get the Perforce host override
```

<a id="sym-153064"></a>

## FPerforceSourceControlSettings::SetHostOverride

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 38 · prototype

```
void FPerforceSourceControlSettings::SetHostOverride(const FString & InString)
```

[Разбор связанной реализации](symbols-0154.md#sym-153043)

Комментарий исходника

```
Set the Perforce host override
```

<a id="sym-153065"></a>

## FPerforceSourceControlSettings::GetChangelistNumber

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 41 · prototype

```
const FString & FPerforceSourceControlSettings::GetChangelistNumber() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153044)

Комментарий исходника

```
Get the perforce cl we should use for this run (useful in commandlets) returns empty string if there is no cl
```

<a id="sym-153066"></a>

## FPerforceSourceControlSettings::SetChangelistNumber

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 43 · prototype

```
void FPerforceSourceControlSettings::SetChangelistNumber(const FString & InString)
```

[Разбор связанной реализации](symbols-0154.md#sym-153045)

<a id="sym-153067"></a>

## FPerforceSourceControlSettings::GetUseP4Config

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 46 · prototype

```
bool FPerforceSourceControlSettings::GetUseP4Config() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153046)

Комментарий исходника

```
Import the P4USER, P4PORT, P4CLIENT from the P4 environment if set.
```

<a id="sym-153068"></a>

## FPerforceSourceControlSettings::SetUseP4Config

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 48 · prototype

```
void FPerforceSourceControlSettings::SetUseP4Config(bool bInUseP4Config)
```

[Разбор связанной реализации](symbols-0154.md#sym-153047)

<a id="sym-153069"></a>

## FPerforceSourceControlSettings::SetAllowSave

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 51 · prototype

```
void FPerforceSourceControlSettings::SetAllowSave(bool bFlag)
```

[Разбор связанной реализации](symbols-0154.md#sym-153049)

Комментарий исходника

```
When set to true the settings can be saved to an ini file, when false nothing will be saved
```

<a id="sym-153070"></a>

## FPerforceSourceControlSettings::SetAllowLoad

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 54 · prototype

```
void FPerforceSourceControlSettings::SetAllowLoad(bool bFlag)
```

[Разбор связанной реализации](symbols-0154.md#sym-153050)

Комментарий исходника

```
When set to true the settings can be read from an ini file, when false nothing will be read
```

<a id="sym-153071"></a>

## FPerforceSourceControlSettings::LoadSettings

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 57 · prototype

```
void FPerforceSourceControlSettings::LoadSettings()
```

[Разбор связанной реализации](symbols-0154.md#sym-153051)

Комментарий исходника

```
Load settings from ini file
```

<a id="sym-153072"></a>

## FPerforceSourceControlSettings::SaveSettings

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 60 · prototype

```
void FPerforceSourceControlSettings::SaveSettings() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153052)

Комментарий исходника

```
Save settings to ini file
```

<a id="sym-153073"></a>

## FPerforceSourceControlSettings::GetConnectionInfo

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 63 · prototype

```
FPerforceConnectionInfo FPerforceSourceControlSettings::GetConnectionInfo() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153054)

Комментарий исходника

```
Get the credentials we use to access the server - only call on the game thread
```

<a id="sym-153074"></a>

## FPerforceSourceControlSettings::ImportP4Config

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 67 · prototype

```
void FPerforceSourceControlSettings::ImportP4Config()
```

[Разбор связанной реализации](symbols-0154.md#sym-153048)

<a id="sym-153075"></a>

## FPerforceSourceControlSettings::GetSCCProvider

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlSettings.h, строка 79 · function

```
const FPerforceSourceControlProvider & FPerforceSourceControlSettings::GetSCCProvider() const
```

Границы Ctags · строки 79–82

```
81 Возвращает SCCProvider
```

<a id="sym-153076"></a>

## FPerforceSourceControlState::FPerforceSourceControlState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 16 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPerforceSourceControlState::FPerforceSourceControlState()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153077"></a>

## FPerforceSourceControlState::FPerforceSourceControlState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 17 · prototype

```
FPerforceSourceControlState::FPerforceSourceControlState(const FPerforceSourceControlState & Other)
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153078"></a>

## FPerforceSourceControlState::FPerforceSourceControlState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 18 · prototype

```
FPerforceSourceControlState::FPerforceSourceControlState(FPerforceSourceControlState && Other)
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153079"></a>

## FPerforceSourceControlState::operator =

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 19 · prototype

```
FPerforceSourceControlState & FPerforceSourceControlState::operator =(const FPerforceSourceControlState & Other)
```

Явное объявление · строки 19–19

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-153080"></a>

## FPerforceSourceControlState::operator =

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 20 · prototype

```
FPerforceSourceControlState & FPerforceSourceControlState::operator =(FPerforceSourceControlState && Other)
```

Явное объявление · строки 20–20

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-153081"></a>

## FPerforceSourceControlState::GetHistorySize

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 37 · function

```
int32 FPerforceSourceControlState::GetHistorySize() const
```

Возвращает результат History.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает History.Num()
```

<a id="sym-153082"></a>

## FPerforceSourceControlState::GetHistoryItem

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 42 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPerforceSourceControlState::GetHistoryItem(int32 HistoryIndex) const
```

AST · строки 42–46

```
44 Вызывает check(History.IsValidIndex(HistoryIndex))
45 Возвращает History[HistoryIndex]
```

<a id="sym-153083"></a>

## FPerforceSourceControlState::FindHistoryRevision

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 48 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPerforceSourceControlState::FindHistoryRevision(int32 RevisionNumber) const
```

AST · строки 48–59

```
50 Цикл — for(auto Iter(History.CreateConstIterator()); Iter; Iter++)
52   Если ((*Iter)->GetRevisionNumber() == RevisionNumber)
54     Возвращает *Iter
58 Возвращает nullptr
```

<a id="sym-153084"></a>

## FPerforceSourceControlState::FindHistoryRevision

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 61 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPerforceSourceControlState::FindHistoryRevision(const FString & InRevision) const
```

AST · строки 61–72

```
63 Перебор — for(const auto& Revision : History)
65   Если (Revision->GetRevision() == InRevision)
67     Возвращает Revision
71 Возвращает nullptr
```

<a id="sym-153085"></a>

## FPerforceSourceControlState::IsCheckedOutInOtherBranch

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 75 · function

```
bool FPerforceSourceControlState::IsCheckedOutInOtherBranch(const FString & CurrentBranch) const
```

AST · строки 75–78

```
77 Возвращает (CheckedOutBranches.Num() > 0 && !CheckedOutBranches.Contains(CurrentBranch.Len() ? CurrentBranch : FEngineVersion::Current().GetBranch()))
```

<a id="sym-153086"></a>

## FPerforceSourceControlState::IsModifiedInOtherBranch

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 80 · function

```
bool FPerforceSourceControlState::IsModifiedInOtherBranch(const FString & CurrentBranch) const
```

AST · строки 80–83

```
82 Возвращает !HeadBranch.IsEmpty() && (HeadBranch != TEXT("*CurrentBranch")) && ( HeadBranch != (CurrentBranch.Len() ? CurrentBranch : FEngineVersion::Current().GetBranch()))
```

<a id="sym-153087"></a>

## FPerforceSourceControlState::GetOtherBranchHeadModification

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 85 · function

```
bool FPerforceSourceControlState::GetOtherBranchHeadModification(FString & HeadBranchOut,FString & ActionOut,int32 & HeadChangeListOut) const
```

AST · строки 85–97

```
87 Если (HeadBranch == TEXT("*CurrentBranch"))
89   Возвращает false
92 Записывает в HeadBranchOut значение HeadBranch
93 Записывает в ActionOut значение HeadAction
94 Записывает в HeadChangeListOut значение HeadChangeList
96 Возвращает !HeadBranchOut.IsEmpty()
```

<a id="sym-153088"></a>

## FPerforceSourceControlState::GetCheckInIdentifier

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 99 · function

```
FSourceControlChangelistPtr FPerforceSourceControlState::GetCheckInIdentifier() const
```

AST · строки 99–102

```
101 Возвращает MakeShared<FPerforceSourceControlChangelist>(Changelist)
```

<a id="sym-153089"></a>

## FPerforceSourceControlState::GetCurrentRevision

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 104 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPerforceSourceControlState::GetCurrentRevision() const
```

AST · строки 104–112

```
106 Если (LocalRevNumber == INVALID_REVISION)
108   Возвращает nullptr
111 Возвращает FindHistoryRevision(LocalRevNumber)
```

<a id="sym-153090"></a>

## FPerforceSourceControlState::GetResolveInfo

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 114 · function

```
ISourceControlState::FResolveInfo FPerforceSourceControlState::GetResolveInfo() const
```

AST · строки 114–117

```
116 Возвращает PendingResolveInfo
```

<a id="sym-153091"></a>

## FPerforceSourceControlState::GetIcon

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 120 · function

```
FSlateIcon FPerforceSourceControlState::GetIcon() const
```

AST · строки 120–165

```
122 Если (IsConflicted())
124   Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Conflicted")
126 Если (!IsCurrent())
128   Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.NotAtHeadRevision")
130 Иначе
130   Если (State != EPerforceState::CheckedOut && State != EPerforceState::CheckedOutOther)
132     Если (IsCheckedOutInOtherBranch())
134       Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.CheckedOutByOtherUserOtherBranch", NAME_None, "RevisionControl.CheckedOutByOtherUserOtherBranchBadge")
137     Если (IsModifiedInOtherBranch())
139       Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.ModifiedOtherBranch", NAME_None, "RevisionControl.ModifiedBadge")
143 Выбор ветви — switch (State)
145   Ветка default
146   Ветка EPerforceState::DontCare
147     Возвращает FSlateIcon()
148   Ветка EPerforceState::CheckedOut
149     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.CheckedOut")
150   Ветка EPerforceState::ReadOnly
151     Возвращает FSlateIcon()
152   Ветка EPerforceState::NotInDepot
153     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.NotInDepot")
154   Ветка EPerforceState::CheckedOutOther
155     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.CheckedOutByOtherUser", NAME_None, "RevisionControl.CheckedOutByOtherUserBadge")
156   Ветка EPerforceState::Ignore
157     Возвращает FSlateIcon()
158   Ветка EPerforceState::OpenForAdd
159     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.OpenForAdd")
160   Ветка EPerforceState::MarkedForDelete
161     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.MarkedForDelete")
162   Ветка EPerforceState::Branched
163     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Branched")
```

<a id="sym-153092"></a>

## FPerforceSourceControlState::GetDisplayName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 168 · function

```
FText FPerforceSourceControlState::GetDisplayName() const
```

AST · строки 168–213

```
170 Если ( IsConflicted() )
172   Возвращает LOCTEXT("Conflicted", "Conflicted")
174 Иначе
174   Если ( !IsCurrent() )
176     Возвращает LOCTEXT("NotCurrent", "Not current")
178   Иначе
178     Если (State != EPerforceState::CheckedOut && State != EPerforceState::CheckedOutOther)
180       Если (IsCheckedOutInOtherBranch())
182         Возвращает FText::Format(LOCTEXT("CheckedOutOther", "Checked out by: {0}"), FText::FromString(OtherUserBranchCheckedOuts))
185       Если (IsModifiedInOtherBranch())
187         Возвращает FText::Format(LOCTEXT("ModifiedOtherBranch", "Modified in branch: {0}"), FText::FromString(HeadBranch))
191 Выбор ветви — switch(State)
193   Ветка default
194   Ветка EPerforceState::DontCare
195     Возвращает LOCTEXT("Unknown", "Unknown")
196   Ветка EPerforceState::CheckedOut
197     Возвращает LOCTEXT("CheckedOut", "Checked out")
198   Ветка EPerforceState::ReadOnly
199     Возвращает LOCTEXT("ReadOnly", "Read only")
200   Ветка EPerforceState::NotInDepot
201     Возвращает LOCTEXT("NotInDepot", "Not in depot")
202   Ветка EPerforceState::CheckedOutOther
203     Возвращает FText::Format( LOCTEXT("CheckedOutOther", "Checked out by: {0}"), FText::FromString(OtherUserCheckedOut) )
204   Ветка EPerforceState::Ignore
205     Возвращает LOCTEXT("Ignore", "Ignore")
206   Ветка EPerforceState::OpenForAdd
207     Возвращает LOCTEXT("OpenedForAdd", "Opened for add")
208   Ветка EPerforceState::MarkedForDelete
209     Возвращает LOCTEXT("MarkedForDelete", "Marked for delete")
210   Ветка EPerforceState::Branched
211     Возвращает LOCTEXT("Branched", "Branched")
```

<a id="sym-153093"></a>

## FPerforceSourceControlState::GetDisplayTooltip

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 215 · function

```
FText FPerforceSourceControlState::GetDisplayTooltip() const
```

AST · строки 215–261

```
217 Если (IsConflicted())
219   Возвращает LOCTEXT("Conflicted_Tooltip", "The file has local changes that need to be resolved with changes submitted to the Perforce depot")
221 Иначе
221   Если ( !IsCurrent() )
223     Возвращает LOCTEXT("NotCurrent_Tooltip", "The file is not at the head revision")
225   Иначе
225     Если (State != EPerforceState::CheckedOut && State != EPerforceState::CheckedOutOther)
227       Если (IsCheckedOutInOtherBranch())
229         Возвращает FText::Format(LOCTEXT("CheckedOutOther_Tooltip", "Checked out by: {0}"), FText::FromString(GetOtherUserBranchCheckedOuts()))
231       Иначе
231         Если (IsModifiedInOtherBranch())
233           Объявляет — FNumberFormattingOptions NoCommas;
234           Записывает в NoCommas.UseGrouping значение false
235           Возвращает FText::Format(LOCTEXT("ModifiedOtherBranch_Tooltip", "Modified in branch: {0} CL:{1} ({2})"), FText::FromString(HeadBranch), FText::AsNumber(HeadChangeList, &NoCommas), FText::FromString(HeadAction))
239 Выбор ветви — switch(State)
241   Ветка default
242   Ветка EPerforceState::DontCare
243     Возвращает LOCTEXT("Unknown_Tooltip", "The file status is unknown")
244   Ветка EPerforceState::CheckedOut
245     Возвращает LOCTEXT("CheckedOut_Tooltip", "The file is checked out")
246   Ветка EPerforceState::ReadOnly
247     Возвращает LOCTEXT("ReadOnly_Tooltip", "The file is marked locally as read-only")
248   Ветка EPerforceState::NotInDepot
249     Возвращает LOCTEXT("NotInDepot_Tooltip", "The file is not present in the Perforce depot")
250   Ветка EPerforceState::CheckedOutOther
251     Возвращает FText::Format( LOCTEXT("CheckedOutOther_Tooltip", "Checked out by: {0}"), FText::FromString(OtherUserCheckedOut) )
252   Ветка EPerforceState::Ignore
253     Возвращает LOCTEXT("Ignore_Tooltip", "The file is ignored by Perforce")
254   Ветка EPerforceState::OpenForAdd
255     Возвращает LOCTEXT("OpenedForAdd_Tooltip", "The file is opened for add")
256   Ветка EPerforceState::MarkedForDelete
257     Возвращает LOCTEXT("MarkedForDelete_Tooltip", "The file is marked for delete")
258   Ветка EPerforceState::Branched
259     Возвращает LOCTEXT("Branched_Tooltip", "The file is opened for branching")
```

<a id="sym-153094"></a>

## FPerforceSourceControlState::GetFilename

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 263 · function

```
const FString & FPerforceSourceControlState::GetFilename() const
```

Границы Ctags · строки 263–266

```
265 Возвращает LocalFilename
```

<a id="sym-153095"></a>

## FPerforceSourceControlState::GetTimeStamp

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 268 · function

```
const FDateTime & FPerforceSourceControlState::GetTimeStamp() const
```

Границы Ctags · строки 268–271

```
270 Возвращает TimeStamp
```

<a id="sym-153096"></a>

## FPerforceSourceControlState::CanCheckIn

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 273 · function

```
bool FPerforceSourceControlState::CanCheckIn() const
```

AST · строки 273–280

```
275 Возвращает ( (State == EPerforceState::CheckedOut) || (State == EPerforceState::OpenForAdd) || (State == EPerforceState::MarkedForDelete) || (State == EPerforceState::Branched) ) && !IsConflicted() && IsCurrent()
```

<a id="sym-153097"></a>

## FPerforceSourceControlState::CanCheckout

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 282 · function

```
bool FPerforceSourceControlState::CanCheckout() const
```

AST · строки 282–305

```
284 Объявляет — bool bCanDoCheckout = false;
286 Объявляет — const bool bIsInP4NotCheckedOut = State == EPerforceState::ReadOnly;
287 Объявляет — const bool bIsOpenForBranch = State == EPerforceState::Branched;
288 Если (!bBinary && !bExclusiveCheckout)
292   Объявляет — const bool bIsCheckedOutElseWhere = State == EPerforceState::CheckedOutOther;
293   Записывает в bCanDoCheckout значение bIsInP4NotCheckedOut || bIsCheckedOutElseWhere || bIsOpenForBranch
297 Иначе
301   Записывает в bCanDoCheckout значение (bIsInP4NotCheckedOut || bIsOpenForBranch) && IsCurrent()
304 Возвращает bCanDoCheckout
```

<a id="sym-153098"></a>

## FPerforceSourceControlState::IsCheckedOut

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 307 · function

```
bool FPerforceSourceControlState::IsCheckedOut() const
```

Результат определяет оператор == для левого операнда State и правого операнда EPerforceState::CheckedOut.

AST · строки 307–310

```
309 Возвращает State == EPerforceState::CheckedOut
```

<a id="sym-153099"></a>

## FPerforceSourceControlState::IsCheckedOutOther

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 312 · function

```
bool FPerforceSourceControlState::IsCheckedOutOther(FString * Who) const
```

AST · строки 312–319

```
314 Если (Who != nullptr)
316   Записывает в *Who значение OtherUserCheckedOut
318 Возвращает State == EPerforceState::CheckedOutOther
```

<a id="sym-153100"></a>

## FPerforceSourceControlState::IsCurrent

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 321 · function

```
bool FPerforceSourceControlState::IsCurrent() const
```

Результат определяет оператор == для левого операнда LocalRevNumber и правого операнда DepotRevNumber.

AST · строки 321–324

```
323 Возвращает LocalRevNumber == DepotRevNumber
```

<a id="sym-153101"></a>

## FPerforceSourceControlState::IsSourceControlled

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 326 · function

```
bool FPerforceSourceControlState::IsSourceControlled() const
```

AST · строки 326–329

```
328 Возвращает State != EPerforceState::NotInDepot && State != EPerforceState::NotUnderClientRoot
```

<a id="sym-153102"></a>

## FPerforceSourceControlState::IsAdded

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 331 · function

```
bool FPerforceSourceControlState::IsAdded() const
```

Результат определяет оператор == для левого операнда State и правого операнда EPerforceState::OpenForAdd.

AST · строки 331–334

```
333 Возвращает State == EPerforceState::OpenForAdd
```

<a id="sym-153103"></a>

## FPerforceSourceControlState::IsDeleted

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 336 · function

```
bool FPerforceSourceControlState::IsDeleted() const
```

Результат определяет оператор == для левого операнда State и правого операнда EPerforceState::MarkedForDelete.

AST · строки 336–339

```
338 Возвращает State == EPerforceState::MarkedForDelete
```

<a id="sym-153104"></a>

## FPerforceSourceControlState::IsIgnored

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 341 · function

```
bool FPerforceSourceControlState::IsIgnored() const
```

Результат определяет оператор == для левого операнда State и правого операнда EPerforceState::Ignore.

AST · строки 341–344

```
343 Возвращает State == EPerforceState::Ignore
```

<a id="sym-153105"></a>

## FPerforceSourceControlState::CanEdit

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 346 · function

```
bool FPerforceSourceControlState::CanEdit() const
```

AST · строки 346–349

```
348 Возвращает State == EPerforceState::CheckedOut || State == EPerforceState::OpenForAdd || State == EPerforceState::Branched
```

<a id="sym-153106"></a>

## FPerforceSourceControlState::CanDelete

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 351 · function

```
bool FPerforceSourceControlState::CanDelete() const
```

AST · строки 351–354

```
353 Возвращает !IsCheckedOutOther() && IsSourceControlled() && IsCurrent()
```

<a id="sym-153107"></a>

## FPerforceSourceControlState::IsUnknown

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 356 · function

```
bool FPerforceSourceControlState::IsUnknown() const
```

Результат определяет оператор == для левого операнда State и правого операнда EPerforceState::DontCare.

AST · строки 356–359

```
358 Возвращает State == EPerforceState::DontCare
```

<a id="sym-153108"></a>

## FPerforceSourceControlState::IsModified

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 361 · function

```
bool FPerforceSourceControlState::IsModified() const
```

AST · строки 361–364

```
363 Возвращает bModifed
```

<a id="sym-153109"></a>

## FPerforceSourceControlState::CanAdd

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 366 · function

```
bool FPerforceSourceControlState::CanAdd() const
```

Результат определяет оператор == для левого операнда State и правого операнда EPerforceState::NotInDepot.

AST · строки 366–369

```
368 Возвращает State == EPerforceState::NotInDepot
```

<a id="sym-153110"></a>

## FPerforceSourceControlState::CanRevert

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 371 · function

```
bool FPerforceSourceControlState::CanRevert() const
```

AST · строки 371–381

```
373 Объявляет — bool bCanRevert = IsCheckedOut() || IsAdded();
375 Если (UE::RevisionControl::Perforce::CVarAllowRevertDeletedFiles->GetBool())
377   Обновляет bCanRevert операцией |= с IsDeleted()
380 Возвращает bCanRevert
```

<a id="sym-153111"></a>

## FPerforceSourceControlState::Update

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.cpp, строка 383 · function

```
void FPerforceSourceControlState::Update(const FPerforceSourceControlState & InOther,const FDateTime * InTimeStamp)
```

AST · строки 383–469

```
385 Вызывает check(InOther.LocalFilename == LocalFilename)
387 Если (InOther.History.Num() != 0)
389   Записывает в History значение InOther.History
392 Если (InOther.DepotFilename.Len() != 0)
394   Записывает в DepotFilename значение InOther.DepotFilename
397 Если (InOther.OtherUserCheckedOut.Len() != 0)
399   Записывает в OtherUserCheckedOut значение InOther.OtherUserCheckedOut
402 Если (InOther.State != EPerforceState::DontCare)
404   Записывает в State значение InOther.State
407 Если (InOther.DepotRevNumber != INVALID_REVISION)
409   Записывает в DepotRevNumber значение InOther.DepotRevNumber
412 Если (InOther.LocalRevNumber != INVALID_REVISION)
414   Записывает в LocalRevNumber значение InOther.LocalRevNumber
417 Если (InOther.PendingResolveInfo.IsValid())
419   Записывает в PendingResolveInfo значение InOther.PendingResolveInfo
424 Обновляет bModifed операцией |= с InOther.bModifed
427 Записывает в bBinary значение InOther.bBinary
428 Записывает в bExclusiveCheckout значение InOther.bExclusiveCheckout
430 Если (InOther.Changelist.IsInitialized())
432   Записывает в Changelist значение InOther.Changelist
435 Если (InTimeStamp)
437   Записывает в TimeStamp значение *InTimeStamp
440 Если (InOther.HeadBranch.Len() != 0)
442   Записывает в HeadBranch значение InOther.HeadBranch
445 Если (InOther.HeadAction.Len() != 0)
447   Записывает в HeadAction значение InOther.HeadAction
450 Если (InOther.HeadModTime != 0)
452   Записывает в HeadModTime значение InOther.HeadModTime
455 Если (InOther.HeadChangeList != 0)
457   Записывает в HeadChangeList значение InOther.HeadChangeList
460 Если (InOther.CheckedOutBranches.Num() != 0)
462   Записывает в CheckedOutBranches значение InOther.CheckedOutBranches
465 Если (InOther.OtherUserBranchCheckedOuts.Len() != 0)
467   Записывает в OtherUserBranchCheckedOuts значение InOther.OtherUserBranchCheckedOuts
```

<a id="sym-153112"></a>

## FPerforceSourceControlState::FPerforceSourceControlState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 52 · function

```
FPerforceSourceControlState::FPerforceSourceControlState(const FString & InLocalFilename,EPerforceState::Type InState=EPerforceState::DontCare)
```

AST · строки 52–64

```
53 Инициализирует — : LocalFilename(InLocalFilename) , State(InState) , DepotRevNumber(INVALID_REVISION) , LocalRevNumber(INVALID_REVISION) , bModifed(false) , bBinary(false) , bExclusiveCheckout(false) , TimeStamp(0) , HeadModTime(0) , HeadChangeList(0)
63 Пустое тело функции.
```

<a id="sym-153113"></a>

## FPerforceSourceControlState::FPerforceSourceControlState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 66 · prototype

```
FPerforceSourceControlState::FPerforceSourceControlState()
```

[Разбор связанной реализации](symbols-0154.md#sym-153076)

<a id="sym-153114"></a>

## FPerforceSourceControlState::FPerforceSourceControlState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 67 · prototype

```
FPerforceSourceControlState::FPerforceSourceControlState(const FPerforceSourceControlState & Other)
```

[Разбор связанной реализации](symbols-0154.md#sym-153077)

<a id="sym-153115"></a>

## FPerforceSourceControlState::FPerforceSourceControlState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 68 · prototype

```
FPerforceSourceControlState::FPerforceSourceControlState(FPerforceSourceControlState && Other)
```

[Разбор связанной реализации](symbols-0154.md#sym-153078)

<a id="sym-153116"></a>

## FPerforceSourceControlState::operator =

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 69 · prototype

```
FPerforceSourceControlState & FPerforceSourceControlState::operator =(const FPerforceSourceControlState & Other)
```

[Разбор связанной реализации](symbols-0154.md#sym-153079)

<a id="sym-153117"></a>

## FPerforceSourceControlState::operator =

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 70 · prototype

```
FPerforceSourceControlState & FPerforceSourceControlState::operator =(FPerforceSourceControlState && Other)
```

[Разбор связанной реализации](symbols-0154.md#sym-153080)

<a id="sym-153118"></a>

## FPerforceSourceControlState::GetHistorySize

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 73 · prototype

```
int32 FPerforceSourceControlState::GetHistorySize() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153081)

Комментарий исходника

```
ISourceControlState interface
```

<a id="sym-153119"></a>

## FPerforceSourceControlState::GetHistoryItem

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 74 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPerforceSourceControlState::GetHistoryItem(int32 HistoryIndex) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153082)

<a id="sym-153120"></a>

## FPerforceSourceControlState::FindHistoryRevision

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 75 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPerforceSourceControlState::FindHistoryRevision(int32 RevisionNumber) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153083)

<a id="sym-153121"></a>

## FPerforceSourceControlState::FindHistoryRevision

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 76 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPerforceSourceControlState::FindHistoryRevision(const FString & InRevision) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153084)

<a id="sym-153122"></a>

## FPerforceSourceControlState::GetResolveInfo

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 77 · prototype

```
FResolveInfo FPerforceSourceControlState::GetResolveInfo() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153090)

<a id="sym-153123"></a>

## FPerforceSourceControlState::GetCurrentRevision

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 78 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPerforceSourceControlState::GetCurrentRevision() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153089)

<a id="sym-153124"></a>

## FPerforceSourceControlState::GetIcon

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 80 · prototype

```
FSlateIcon FPerforceSourceControlState::GetIcon() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153091)

<a id="sym-153125"></a>

## FPerforceSourceControlState::GetDisplayName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 82 · prototype

```
FText FPerforceSourceControlState::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153092)

<a id="sym-153126"></a>

## FPerforceSourceControlState::GetDisplayTooltip

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 83 · prototype

```
FText FPerforceSourceControlState::GetDisplayTooltip() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153093)

<a id="sym-153127"></a>

## FPerforceSourceControlState::GetFilename

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 84 · prototype

```
const FString & FPerforceSourceControlState::GetFilename() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153094)

<a id="sym-153128"></a>

## FPerforceSourceControlState::GetTimeStamp

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 85 · prototype

```
const FDateTime & FPerforceSourceControlState::GetTimeStamp() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153095)

<a id="sym-153129"></a>

## FPerforceSourceControlState::CanCheckIn

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 86 · prototype

```
bool FPerforceSourceControlState::CanCheckIn() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153096)

<a id="sym-153130"></a>

## FPerforceSourceControlState::CanCheckout

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 87 · prototype

```
bool FPerforceSourceControlState::CanCheckout() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153097)

<a id="sym-153131"></a>

## FPerforceSourceControlState::IsCheckedOut

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 88 · prototype

```
bool FPerforceSourceControlState::IsCheckedOut() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153098)

<a id="sym-153132"></a>

## FPerforceSourceControlState::IsCheckedOutOther

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 89 · prototype

```
bool FPerforceSourceControlState::IsCheckedOutOther(FString * Who=nullptr) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153099)

<a id="sym-153133"></a>

## FPerforceSourceControlState::IsCheckedOutInOtherBranch

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 90 · prototype

```
bool FPerforceSourceControlState::IsCheckedOutInOtherBranch(const FString & CurrentBranch=FString ()) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153085)

<a id="sym-153134"></a>

## FPerforceSourceControlState::IsModifiedInOtherBranch

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 91 · prototype

```
bool FPerforceSourceControlState::IsModifiedInOtherBranch(const FString & CurrentBranch=FString ()) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153086)

<a id="sym-153135"></a>

## FPerforceSourceControlState::IsCheckedOutOrModifiedInOtherBranch

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 92 · function

```
bool FPerforceSourceControlState::IsCheckedOutOrModifiedInOtherBranch(const FString & CurrentBranch=FString ()) const
```

AST · строки 92–92

```
92 Возвращает IsCheckedOutInOtherBranch(CurrentBranch) || IsModifiedInOtherBranch(CurrentBranch)
```

<a id="sym-153136"></a>

## FPerforceSourceControlState::GetCheckedOutBranches

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 93 · function

```
TArray<FString> FPerforceSourceControlState::GetCheckedOutBranches() const
```

AST · строки 93–93

```
93 Возвращает CheckedOutBranches
```

<a id="sym-153137"></a>

## FPerforceSourceControlState::GetOtherUserBranchCheckedOuts

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 94 · function

```
FString FPerforceSourceControlState::GetOtherUserBranchCheckedOuts() const
```

AST · строки 94–94

```
94 Возвращает OtherUserBranchCheckedOuts
```

<a id="sym-153138"></a>

## FPerforceSourceControlState::GetOtherBranchHeadModification

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 95 · prototype

```
bool FPerforceSourceControlState::GetOtherBranchHeadModification(FString & HeadBranchOut,FString & ActionOut,int32 & HeadChangeListOut) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153087)

<a id="sym-153139"></a>

## FPerforceSourceControlState::GetCheckInIdentifier

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 96 · prototype

```
FSourceControlChangelistPtr FPerforceSourceControlState::GetCheckInIdentifier() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153088)

<a id="sym-153140"></a>

## FPerforceSourceControlState::IsCurrent

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 97 · prototype

```
bool FPerforceSourceControlState::IsCurrent() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153100)

<a id="sym-153141"></a>

## FPerforceSourceControlState::IsSourceControlled

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 98 · prototype

```
bool FPerforceSourceControlState::IsSourceControlled() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153101)

<a id="sym-153142"></a>

## FPerforceSourceControlState::IsAdded

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 99 · prototype

```
bool FPerforceSourceControlState::IsAdded() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153102)

<a id="sym-153143"></a>

## FPerforceSourceControlState::IsDeleted

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 100 · prototype

```
bool FPerforceSourceControlState::IsDeleted() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153103)

<a id="sym-153144"></a>

## FPerforceSourceControlState::IsIgnored

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 101 · prototype

```
bool FPerforceSourceControlState::IsIgnored() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153104)

<a id="sym-153145"></a>

## FPerforceSourceControlState::CanEdit

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 102 · prototype

```
bool FPerforceSourceControlState::CanEdit() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153105)

<a id="sym-153146"></a>

## FPerforceSourceControlState::IsUnknown

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 103 · prototype

```
bool FPerforceSourceControlState::IsUnknown() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153107)

<a id="sym-153147"></a>

## FPerforceSourceControlState::IsModified

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 104 · prototype

```
bool FPerforceSourceControlState::IsModified() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153108)

<a id="sym-153148"></a>

## FPerforceSourceControlState::CanAdd

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 105 · prototype

```
bool FPerforceSourceControlState::CanAdd() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153109)

<a id="sym-153149"></a>

## FPerforceSourceControlState::CanDelete

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 106 · prototype

```
bool FPerforceSourceControlState::CanDelete() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153106)

<a id="sym-153150"></a>

## FPerforceSourceControlState::CanRevert

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 107 · prototype

```
bool FPerforceSourceControlState::CanRevert() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153110)

<a id="sym-153151"></a>

## FPerforceSourceControlState::GetState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 110 · function

```
EPerforceState::Type FPerforceSourceControlState::GetState() const
```

AST · строки 110–113

```
112 Возвращает State
```

<a id="sym-153152"></a>

## FPerforceSourceControlState::SetState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 116 · function

```
void FPerforceSourceControlState::SetState(EPerforceState::Type InState)
```

Выполняет присваивание State из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–119

```
118 Записывает в State значение InState
```

<a id="sym-153153"></a>

## FPerforceSourceControlState::Update

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlState.h, строка 122 · prototype

```
void FPerforceSourceControlState::Update(const FPerforceSourceControlState & InOther,const FDateTime * TimeStamp=nullptr)
```

[Разбор связанной реализации](symbols-0154.md#sym-153111)

Комментарий исходника

```
Fills in missing information from other state
```

<a id="sym-153154"></a>

## SPerforceSourceControlSettings::Construct

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 33 · function

```
void SPerforceSourceControlSettings::Construct(const FArguments & InArgs,FPerforceSourceControlProvider * InSCCProvider)
```

AST · строки 33–219

```
35 Вызывает checkf(InSCCProvider != nullptr, TEXT("SPerforceSourceControlSettings Requires a pointer to a valid FPerforceSourceControlProvider to function"))
36 Записывает в SCCProvider значение InSCCProvider
38 Записывает в bAreAdvancedSettingsExpanded значение false
41 Объявляет — FString PortName = GetSCCProvider().AccessSettings().GetPort();
42 Объявляет — FString UserName = GetSCCProvider().AccessSettings().GetUserName();
44 Если (PortName.IsEmpty() && UserName.IsEmpty())
46   Объявляет — ClientApi TestP4;
47   Вызывает TestP4.SetProg("UE")
48   Объявляет — Error P4Error;
49   Вызывает TestP4.Init(&P4Error)
50   Записывает в PortName значение ANSI_TO_TCHAR(TestP4.GetPort().Text())
51   Записывает в UserName значение ANSI_TO_TCHAR(TestP4.GetUser().Text())
52   Вызывает TestP4.Final(&P4Error)
54   Вызывает GetSCCProvider().AccessSettings().SetPort(PortName)
55   Вызывает GetSCCProvider().AccessSettings().SetUserName(UserName)
56   Вызывает GetSCCProvider().AccessSettings().SaveSettings()
59 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(0.0f, 0.0f, 16.0f, 0.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("UseP4ConfigLabel", "Use P4 Config")) .ToolTipText( LOCTEXT("UseP4Config_Tooltip", "Read the P4USER, P4PORT, P4CLIENT from Perforce environment variables and P4CONFIG file rather than the UE project settings files") ) ] +SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("PortLabel", "Server")) .ToolTipText( LOCTEXT("PortLabel_Tooltip", "The server and port for your Perforce server. Usage ServerName:1234.") ) ] +SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("UserNameLabel", "User Name")) .ToolTipText( LOCTEXT("UserNameLabel_Tooltip", "Perforce username.") ) ] +SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("WorkspaceLabel", "Workspace")) .ToolTipText( LOCTEXT("WorkspaceLabel_Tooltip", "Perforce workspace.") ) ] +SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("AutoWorkspaces", "Available Workspaces")) .ToolTipText( LOCTEXT("AutoWorkspaces_Tooltip", "Choose from a list of available workspaces. Requires a server and username before use.") ) ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Visibility(bAllowP4NonTicketBasedLogins ? EVisibility::Visible : EVisibility::Collapsed) .Text(LOCTEXT("HostLabel", "Host")) .ToolTipText(LOCTEXT("HostLabel_Tooltip", "If you wish to impersonate a particular host, enter this here. This is not normally needed.")) ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Visibility(bAllowP4NonTicketBasedLogins ? EVisibility::Visible : EVisibility::Collapsed) .Text(LOCTEXT("PasswordLabel", "Password")) .ToolTipText(LOCTEXT("PasswordLabel_Tooltip", "Perforce password. This normally only needs to be entered if your ticket has expired.")) ] ] +SHorizontalBox::Slot() .FillWidth(2.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) [ SNew(SCheckBox) .IsChecked(this, &SPerforceSourceControlSettings::IsP4ConfigChecked) .OnCheckStateChanged(this, &SPerforceSourceControlSettings::OnP4ConfigCheckStatusChanged) ] +SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) [ SNew(SEditableTextBox) .Text(this, &SPerforceSourceControlSettings::GetPortText) .ToolTipText( LOCTEXT("PortLabel_Tooltip", "The server and port for your Perforce server. Usage ServerName:1234.") ) .OnTextCommitted(this, &SPerforceSourceControlSettings::OnPortTextCommitted) .OnTextChanged(this, &SPerforceSourceControlSettings::OnPortTextCommitted, ETextCommit::Default) .IsEnabled(this, &SPerforceSourceControlSettings::IsP4ConfigDisabled) ] +SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(this, &SPerforceSourceControlSettings::GetUserNameText) .ToolTipText( LOCTEXT("UserNameLabel_Tooltip", "Perforce username.") ) .OnTextCommitted(this, &SPerforceSourceControlSettings::OnUserNameTextCommitted) .OnTextChanged(this, &SPerforceSourceControlSettings::OnUserNameTextCommitted, ETextCommit::Default) .IsEnabled(this, &SPerforceSourceControlSettings::IsP4ConfigDisabled) ] +SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(this, &SPerforceSourceControlSettings::GetWorkspaceText) .ToolTipText( LOCTEXT("WorkspaceLabel_Tooltip", "Perforce workspace.") ) .OnTextCommitted(this, &SPerforceSourceControlSettings::OnWorkspaceTextCommitted) .OnTextChanged(this, &SPerforceSourceControlSettings::OnWorkspaceTextCommitted, ETextCommit::Default) .IsEnabled(this, &SPerforceSourceControlSettings::IsP4ConfigDisabled) ] +SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .VAlign(VAlign_Center) [ SAssignNew(WorkspaceCombo, SComboButton) .OnGetMenuContent(this, &SPerforceSourceControlSettings::OnGetMenuContent) .ContentPadding(1.0f) .ToolTipText( LOCTEXT("AutoWorkspaces_Tooltip", "Choose from a list of available workspaces. Requires a server and username before use.") ) .IsEnabled(this, &SPerforceSourceControlSettings::IsP4ConfigDisabled) .ButtonContent() [ SNew( STextBlock ) .Text( this, &SPerforceSourceControlSettings::OnGetButtonText ) ] ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Visibility(bAllowP4NonTicketBasedLogins ? EVisibility::Visible : EVisibility::Collapsed) .Text(this, &SPerforceSourceControlSettings::GetHostText) .ToolTipText(LOCTEXT("HostLabel_Tooltip", "If you wish to impersonate a particular host, enter this here. This is not normally needed.")) .OnTextCommitted(this, &SPerforceSourceControlSettings::OnHostTextCommitted) .OnTextChanged(this, &SPerforceSourceControlSettings::OnHostTextCommitted, ETextCommit::Default) ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .VAlign(VAlign_Center) [ SAssignNew(PasswordTextBox, SEditableTextBox) .Visibility(bAllowP4NonTicketBasedLogins ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(LOCTEXT("PasswordLabel_Tooltip", "Perforce password. This normally only needs to be entered if your ticket has expired.")) .IsPassword(true) ] ] ]
217 Записывает в State значение ESourceControlOperationState::NotQueried
218 Вызывает QueryWorkspaces()
```

<a id="sym-153155"></a>

## SPerforceSourceControlSettings::GetPassword

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 221 · function

```
FString SPerforceSourceControlSettings::GetPassword()
```

AST · строки 221–228

```
223 Если (PasswordTextBox.IsValid())
225   Возвращает PasswordTextBox.Pin()->GetText().ToString()
227 Возвращает FString()
```

<a id="sym-153156"></a>

## SPerforceSourceControlSettings::Tick

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 230 · function

```
void SPerforceSourceControlSettings::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 230–238

```
233 Если ( FSlateApplication::Get().GetActiveModalWindow().IsValid())
235   Вызывает ISourceControlModule::Get().Tick()
237 Возвращает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime )
```

<a id="sym-153157"></a>

## SPerforceSourceControlSettings::IsP4ConfigChecked

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 240 · function

```
ECheckBoxState SPerforceSourceControlSettings::IsP4ConfigChecked() const
```

AST · строки 240–243

```
242 Возвращает GetSCCProvider().AccessSettings().GetUseP4Config() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-153158"></a>

## SPerforceSourceControlSettings::OnP4ConfigCheckStatusChanged

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 245 · function

```
void SPerforceSourceControlSettings::OnP4ConfigCheckStatusChanged(ECheckBoxState NewState) const
```

AST · строки 245–249

```
247 Вызывает GetSCCProvider().AccessSettings().SetUseP4Config(NewState == ECheckBoxState::Checked)
248 Вызывает GetSCCProvider().AccessSettings().SaveSettings()
```

<a id="sym-153159"></a>

## SPerforceSourceControlSettings::IsP4ConfigDisabled

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 251 · function

```
bool SPerforceSourceControlSettings::IsP4ConfigDisabled() const
```

AST · строки 251–254

```
253 Возвращает !GetSCCProvider().AccessSettings().GetUseP4Config()
```

<a id="sym-153160"></a>

## SPerforceSourceControlSettings::GetPortText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 256 · function

```
FText SPerforceSourceControlSettings::GetPortText() const
```

AST · строки 256–259

```
258 Возвращает FText::FromString(GetSCCProvider().AccessSettings().GetPort())
```

<a id="sym-153161"></a>

## SPerforceSourceControlSettings::OnPortTextCommitted

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 261 · function

```
void SPerforceSourceControlSettings::OnPortTextCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

AST · строки 261–265

```
263 Вызывает GetSCCProvider().AccessSettings().SetPort(InText.ToString())
264 Вызывает GetSCCProvider().AccessSettings().SaveSettings()
```

<a id="sym-153162"></a>

## SPerforceSourceControlSettings::GetUserNameText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 267 · function

```
FText SPerforceSourceControlSettings::GetUserNameText() const
```

AST · строки 267–270

```
269 Возвращает FText::FromString(GetSCCProvider().AccessSettings().GetUserName())
```

<a id="sym-153163"></a>

## SPerforceSourceControlSettings::OnUserNameTextCommitted

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 272 · function

```
void SPerforceSourceControlSettings::OnUserNameTextCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

AST · строки 272–276

```
274 Вызывает GetSCCProvider().AccessSettings().SetUserName(InText.ToString())
275 Вызывает GetSCCProvider().AccessSettings().SaveSettings()
```

<a id="sym-153164"></a>

## SPerforceSourceControlSettings::GetWorkspaceText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 278 · function

```
FText SPerforceSourceControlSettings::GetWorkspaceText() const
```

AST · строки 278–281

```
280 Возвращает FText::FromString(GetSCCProvider().AccessSettings().GetWorkspace())
```

<a id="sym-153165"></a>

## SPerforceSourceControlSettings::OnWorkspaceTextCommitted

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 283 · function

```
void SPerforceSourceControlSettings::OnWorkspaceTextCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

AST · строки 283–287

```
285 Вызывает GetSCCProvider().AccessSettings().SetWorkspace(InText.ToString())
286 Вызывает GetSCCProvider().AccessSettings().SaveSettings()
```

<a id="sym-153166"></a>

## SPerforceSourceControlSettings::GetHostText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 289 · function

```
FText SPerforceSourceControlSettings::GetHostText() const
```

AST · строки 289–292

```
291 Возвращает FText::FromString(GetSCCProvider().AccessSettings().GetHostOverride())
```

<a id="sym-153167"></a>

## SPerforceSourceControlSettings::OnHostTextCommitted

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 294 · function

```
void SPerforceSourceControlSettings::OnHostTextCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

AST · строки 294–298

```
296 Вызывает GetSCCProvider().AccessSettings().SetHostOverride(InText.ToString())
297 Вызывает GetSCCProvider().AccessSettings().SaveSettings()
```

<a id="sym-153168"></a>

## SPerforceSourceControlSettings::QueryWorkspaces

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 300 · function

```
void SPerforceSourceControlSettings::QueryWorkspaces()
```

AST · строки 300–313

```
302 Если (State != ESourceControlOperationState::Querying)
304   Вызывает Workspaces.Empty()
305   Записывает в CurrentWorkspace значение FString()
308   Записывает в GetWorkspacesOperation значение ISourceControlOperation::Create<FGetProjectWorkspaces>()
309   Вызывает GetSCCProvider().Execute(GetWorkspacesOperation.ToSharedRef(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SPerforceSourceControlSettings::OnSourceControlOperationComplete) )
311   Записывает в State значение ESourceControlOperationState::Querying
```

<a id="sym-153169"></a>

## SPerforceSourceControlSettings::OnSourceControlOperationComplete

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 315 · function

```
void SPerforceSourceControlSettings::OnSourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 315–332

```
317 Если (InResult == ECommandResult::Succeeded)
319   Вызывает check(InOperation->GetName() == "GetProjectWorkspaces")
320   Вызывает check(GetWorkspacesOperation == StaticCastSharedRef<FGetProjectWorkspaces>(InOperation))
323   Вызывает Workspaces.Empty()
324   Цикл — for(auto Iter(GetWorkspacesOperation->Results.CreateConstIterator()); Iter; Iter++)
326     Вызывает Workspaces.Add(MakeShareable(new FString(*Iter)))
330 Вызывает GetWorkspacesOperation.Reset()
331 Записывает в State значение ESourceControlOperationState::Queried
```

<a id="sym-153170"></a>

## SPerforceSourceControlSettings::OnGetMenuContent

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 334 · function

```
TSharedRef<SWidget> SPerforceSourceControlSettings::OnGetMenuContent()
```

AST · строки 334–393

```
337 Вызывает QueryWorkspaces()
339 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SPerforceSourceControlSettings::GetThrobberVisibility) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SThrobber) ] +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("WorkspacesOperationInProgress", "Looking for Perforce workspaces...")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked(this, &SPerforceSourceControlSettings::OnCancelWorkspacesRequest) .Content() [ SNew(STextBlock) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) ] ] ] +SHorizontalBox::Slot() .FillWidth(1) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("NoWorkspaces", "No Workspaces found!")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Visibility(this, &SPerforceSourceControlSettings::GetNoWorkspacesVisibility) ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SListView< TSharedRef<FString> >) .ListItemsSource(&Workspaces) .OnGenerateRow(this, &SPerforceSourceControlSettings::OnGenerateWorkspaceRow) .Visibility(this, &SPerforceSourceControlSettings::GetWorkspaceListVisibility) .OnSelectionChanged(this, &SPerforceSourceControlSettings::OnWorkspaceSelected) ]
```

<a id="sym-153171"></a>

## SPerforceSourceControlSettings::GetThrobberVisibility

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 395 · function

```
EVisibility SPerforceSourceControlSettings::GetThrobberVisibility() const
```

AST · строки 395–398

```
397 Возвращает State == ESourceControlOperationState::Querying ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-153172"></a>

## SPerforceSourceControlSettings::GetNoWorkspacesVisibility

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 400 · function

```
EVisibility SPerforceSourceControlSettings::GetNoWorkspacesVisibility() const
```

AST · строки 400–403

```
402 Возвращает State == ESourceControlOperationState::Queried && Workspaces.Num() == 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-153173"></a>

## SPerforceSourceControlSettings::GetWorkspaceListVisibility

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 405 · function

```
EVisibility SPerforceSourceControlSettings::GetWorkspaceListVisibility() const
```

AST · строки 405–408

```
407 Возвращает State == ESourceControlOperationState::Queried && Workspaces.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-153174"></a>

## SPerforceSourceControlSettings::OnGenerateWorkspaceRow

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 410 · function

```
TSharedRef<ITableRow> SPerforceSourceControlSettings::OnGenerateWorkspaceRow(TSharedRef<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 410–425

```
412 Возвращает SNew(SComboRow< TSharedRef<FString> >, OwnerTable) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .Padding(2.0f) [ SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
```

<a id="sym-153175"></a>

## SPerforceSourceControlSettings::OnWorkspaceSelected

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 427 · function

```
void SPerforceSourceControlSettings::OnWorkspaceSelected(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 427–434

```
429 Записывает в CurrentWorkspace значение *InItem
431 Вызывает GetSCCProvider().AccessSettings().SetWorkspace(CurrentWorkspace)
432 Вызывает GetSCCProvider().AccessSettings().SaveSettings()
433 Вызывает WorkspaceCombo->SetIsOpen(false)
```

<a id="sym-153176"></a>

## SPerforceSourceControlSettings::OnGetButtonText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 436 · function

```
FText SPerforceSourceControlSettings::OnGetButtonText() const
```

Возвращает результат FText::FromString с аргументами CurrentWorkspace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает FText::FromString(CurrentWorkspace)
```

<a id="sym-153177"></a>

## SPerforceSourceControlSettings::OnCancelWorkspacesRequest

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 441 · function

```
FReply SPerforceSourceControlSettings::OnCancelWorkspacesRequest() const
```

AST · строки 441–449

```
443 Если (GetWorkspacesOperation.IsValid())
445   Объявляет — ISourceControlModule& SourceControl = FModuleManager::LoadModuleChecked<ISourceControlModule>( "SourceControl" );
446   Вызывает GetSCCProvider().CancelOperation(GetWorkspacesOperation.ToSharedRef())
448 Возвращает FReply::Handled()
```

<a id="sym-153178"></a>

## SPerforceSourceControlSettings::GetAdvancedPulldownImage

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 451 · function

```
const FSlateBrush * SPerforceSourceControlSettings::GetAdvancedPulldownImage() const
```

AST · строки 451–461

```
453 Если ( ExpanderButton->IsHovered() )
455   Возвращает bAreAdvancedSettingsExpanded ? FAppStyle::GetBrush("DetailsView.PulldownArrow.Up.Hovered") : FAppStyle::GetBrush("DetailsView.PulldownArrow.Down.Hovered")
457 Иначе
459   Возвращает bAreAdvancedSettingsExpanded ? FAppStyle::GetBrush("DetailsView.PulldownArrow.Up") : FAppStyle::GetBrush("DetailsView.PulldownArrow.Down")
```

<a id="sym-153179"></a>

## SPerforceSourceControlSettings::GetAdvancedSettingsVisibility

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 463 · function

```
EVisibility SPerforceSourceControlSettings::GetAdvancedSettingsVisibility() const
```

Выбирает возвращаемое выражение по условию bAreAdvancedSettingsExpanded. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 463–466

```
465 Возвращает bAreAdvancedSettingsExpanded ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-153180"></a>

## SPerforceSourceControlSettings::OnAdvancedSettingsClicked

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 468 · function

```
FReply SPerforceSourceControlSettings::OnAdvancedSettingsClicked()
```

AST · строки 468–472

```
470 Записывает в bAreAdvancedSettingsExpanded значение !bAreAdvancedSettingsExpanded
471 Возвращает FReply::Handled()
```

<a id="sym-153181"></a>

## SPerforceSourceControlSettings::GetSCCProvider

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.cpp, строка 474 · function

```
FPerforceSourceControlProvider & SPerforceSourceControlSettings::GetSCCProvider() const
```

Границы Ctags · строки 474–478

```
476 Вызывает check(SCCProvider != nullptr)
477 Возвращает *SCCProvider
```

<a id="sym-153182"></a>

## SPerforceSourceControlSettings::SLATE_BEGIN_ARGS

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 41 · function

```
SPerforceSourceControlSettings::SLATE_BEGIN_ARGS(SPerforceSourceControlSettings)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-153183"></a>

## SPerforceSourceControlSettings::Construct

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 46 · prototype

```
void SPerforceSourceControlSettings::Construct(const FArguments & InArgs,FPerforceSourceControlProvider * InSCCProvider)
```

[Разбор связанной реализации](symbols-0154.md#sym-153154)

<a id="sym-153184"></a>

## SPerforceSourceControlSettings::GetPassword

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 49 · prototype

```
FString SPerforceSourceControlSettings::GetPassword()
```

[Разбор связанной реализации](symbols-0154.md#sym-153155)

Комментарий исходника

```
Get the currently entered password
```

<a id="sym-153185"></a>

## SPerforceSourceControlSettings::Tick

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 51 · prototype

```
void SPerforceSourceControlSettings::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0154.md#sym-153156)

<a id="sym-153186"></a>

## SPerforceSourceControlSettings::QueryWorkspaces

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 55 · prototype

```
void SPerforceSourceControlSettings::QueryWorkspaces()
```

[Разбор связанной реализации](symbols-0154.md#sym-153168)

Комментарий исходника

```
Fire off a source control operation to see what workspaces we have
```

<a id="sym-153187"></a>

## SPerforceSourceControlSettings::IsP4ConfigChecked

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 58 · prototype

```
ECheckBoxState SPerforceSourceControlSettings::IsP4ConfigChecked() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153157)

Комментарий исходника

```
Delegate to check if we should use P4 Config from settings
```

<a id="sym-153188"></a>

## SPerforceSourceControlSettings::OnP4ConfigCheckStatusChanged

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 61 · prototype

```
void SPerforceSourceControlSettings::OnP4ConfigCheckStatusChanged(ECheckBoxState NewState) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153158)

Комментарий исходника

```
Delegate to enable or disable P4 Config
```

<a id="sym-153189"></a>

## SPerforceSourceControlSettings::IsP4ConfigDisabled

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 64 · prototype

```
bool SPerforceSourceControlSettings::IsP4ConfigDisabled() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153159)

Комментарий исходника

```
Delegate to enable Port, Username and input when P4 Config is not used
```

<a id="sym-153190"></a>

## SPerforceSourceControlSettings::GetPortText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 67 · prototype

```
FText SPerforceSourceControlSettings::GetPortText() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153160)

Комментарий исходника

```
Delegate to get port text from settings
```

<a id="sym-153191"></a>

## SPerforceSourceControlSettings::OnPortTextCommitted

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 70 · prototype

```
void SPerforceSourceControlSettings::OnPortTextCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153161)

Комментарий исходника

```
Delegate to commit port text to settings
```

<a id="sym-153192"></a>

## SPerforceSourceControlSettings::GetUserNameText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 73 · prototype

```
FText SPerforceSourceControlSettings::GetUserNameText() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153162)

Комментарий исходника

```
Delegate to get user name text from settings
```

<a id="sym-153193"></a>

## SPerforceSourceControlSettings::OnUserNameTextCommitted

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 76 · prototype

```
void SPerforceSourceControlSettings::OnUserNameTextCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153163)

Комментарий исходника

```
Delegate to commit user name text to settings
```

<a id="sym-153194"></a>

## SPerforceSourceControlSettings::GetWorkspaceText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 79 · prototype

```
FText SPerforceSourceControlSettings::GetWorkspaceText() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153164)

Комментарий исходника

```
Delegate to get workspace text from settings
```

<a id="sym-153195"></a>

## SPerforceSourceControlSettings::OnWorkspaceTextCommitted

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 82 · prototype

```
void SPerforceSourceControlSettings::OnWorkspaceTextCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153165)

Комментарий исходника

```
Delegate to commit workspace text to settings
```

<a id="sym-153196"></a>

## SPerforceSourceControlSettings::GetHostText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 85 · prototype

```
FText SPerforceSourceControlSettings::GetHostText() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153166)

Комментарий исходника

```
Delegate to get host text from settings
```

<a id="sym-153197"></a>

## SPerforceSourceControlSettings::OnHostTextCommitted

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 88 · prototype

```
void SPerforceSourceControlSettings::OnHostTextCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153167)

Комментарий исходника

```
Delegate to commit host text to settings
```

<a id="sym-153198"></a>

## SPerforceSourceControlSettings::OnSourceControlOperationComplete

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 91 · prototype

```
void SPerforceSourceControlSettings::OnSourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0154.md#sym-153169)

Комментарий исходника

```
Delegate called when a source control operation has completed
```

<a id="sym-153199"></a>

## SPerforceSourceControlSettings::OnGetMenuContent

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 94 · prototype

```
TSharedRef<SWidget> SPerforceSourceControlSettings::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-0154.md#sym-153170)

Комментарий исходника

```
Delegate for the auto workspaces dropdown menu content
```

<a id="sym-153200"></a>

## SPerforceSourceControlSettings::GetThrobberVisibility

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 97 · prototype

```
EVisibility SPerforceSourceControlSettings::GetThrobberVisibility() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153171)

Комментарий исходника

```
Delegate controlling the visibility of the throbber
```

<a id="sym-153201"></a>

## SPerforceSourceControlSettings::GetNoWorkspacesVisibility

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 100 · prototype

```
EVisibility SPerforceSourceControlSettings::GetNoWorkspacesVisibility() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153172)

Комментарий исходника

```
Delegate controlling the visibility 'no workspaces' message
```

<a id="sym-153202"></a>

## SPerforceSourceControlSettings::GetWorkspaceListVisibility

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 103 · prototype

```
EVisibility SPerforceSourceControlSettings::GetWorkspaceListVisibility() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153173)

Комментарий исходника

```
Delegate controlling the visibility of the workspace list
```

<a id="sym-153203"></a>

## SPerforceSourceControlSettings::OnGenerateWorkspaceRow

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 106 · prototype

```
TSharedRef<class ITableRow> SPerforceSourceControlSettings::OnGenerateWorkspaceRow(TSharedRef<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153174)

Комментарий исходника

```
Delegate to generate a row in the workspace list
```

<a id="sym-153204"></a>

## SPerforceSourceControlSettings::OnWorkspaceSelected

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 109 · prototype

```
void SPerforceSourceControlSettings::OnWorkspaceSelected(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0154.md#sym-153175)

Комментарий исходника

```
Delegate for when a workspace item is clicked
```

<a id="sym-153205"></a>

## SPerforceSourceControlSettings::OnGetButtonText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 112 · prototype

```
FText SPerforceSourceControlSettings::OnGetButtonText() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153176)

Комментарий исходника

```
Delegate for the auto workspaces dropdown button text
```

<a id="sym-153206"></a>

## SPerforceSourceControlSettings::OnCancelWorkspacesRequest

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 115 · prototype

```
FReply SPerforceSourceControlSettings::OnCancelWorkspacesRequest() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153177)

Комментарий исходника

```
Delegate that cancels the workspace request in progress
```

<a id="sym-153207"></a>

## SPerforceSourceControlSettings::GetAdvancedPulldownImage

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 118 · prototype

```
const FSlateBrush * SPerforceSourceControlSettings::GetAdvancedPulldownImage() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153178)

Комментарий исходника

```
Get the image to display on the advanced pulldown
```

<a id="sym-153208"></a>

## SPerforceSourceControlSettings::GetAdvancedSettingsVisibility

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 121 · prototype

```
EVisibility SPerforceSourceControlSettings::GetAdvancedSettingsVisibility() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153179)

Комментарий исходника

```
Get the visibility of the advanced settings
```

<a id="sym-153209"></a>

## SPerforceSourceControlSettings::OnAdvancedSettingsClicked

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 124 · prototype

```
FReply SPerforceSourceControlSettings::OnAdvancedSettingsClicked()
```

[Разбор связанной реализации](symbols-0154.md#sym-153180)

Комментарий исходника

```
Toggle advanced settings
```

<a id="sym-153210"></a>

## SPerforceSourceControlSettings::GetSCCProvider

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/SPerforceSourceControlSettings.h, строка 126 · prototype

```
FPerforceSourceControlProvider & SPerforceSourceControlSettings::GetSCCProvider() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153181)

<a id="sym-153211"></a>

## FPerforceSourceControlChangeStatusOperation::~FPerforceSourceControlChangeStatusOperation

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Public/PerforceSourceControlChangeStatusOperation.h, строка 30 · prototype

```
FPerforceSourceControlChangeStatusOperation::~FPerforceSourceControlChangeStatusOperation()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153212"></a>

## FPerforceSourceControlChangeStatusOperation::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Public/PerforceSourceControlChangeStatusOperation.h, строка 32 · function

```
FName FPerforceSourceControlChangeStatusOperation::GetName() const
```

AST · строки 32–32

```
32 Возвращает "ChangeStatus"
```

<a id="sym-153213"></a>

## FPixWinPluginCommands::RegisterCommands

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginCommands.cpp, строка 9 · function

```
void FPixWinPluginCommands::RegisterCommands()
```

AST · строки 9–12

```
11 Вызывает UI_COMMAND(CaptureFrame, "Capture Frame", "Captures the next frame and launches the PIX UI if not attached (Alt+F12)", EUserInterfaceActionType::Button, FInputChord(EKeys::F12, EModifierKey::Alt))
```

<a id="sym-153214"></a>

## FPixWinPluginCommands::FPixWinPluginCommands

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginCommands.h, строка 13 · function

```
FPixWinPluginCommands::FPixWinPluginCommands()
```

AST · строки 13–16

```
14 Инициализирует — : TCommands<FPixWinPluginCommands>(TEXT("PixWinPlugin"), NSLOCTEXT("Contexts", "PixWinPlugin", "PixWin Plugin"), NAME_None, FPixWinPluginStyle::Get()->GetStyleSetName())
15 Пустое тело функции.
```

<a id="sym-153215"></a>

## FPixWinPluginCommands::RegisterCommands

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginCommands.h, строка 18 · prototype

```
void FPixWinPluginCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0154.md#sym-153213)

<a id="sym-153216"></a>

## DEFINE_LOG_CATEGORY

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 36 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY(PixWinPlugin)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-153217"></a>

## MakeWinPixCaptureFilePath

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 40 · function

```
FString MakeWinPixCaptureFilePath(const FString & InFilename)
```

AST · строки 40–54

```
42 Объявляет — FString Filename = InFilename;
43 Если (Filename.IsEmpty())
45   Объявляет — const FDateTime DateTime = FDateTime::Now();
46   Записывает в Filename значение FString(TEXT("UEPixCapture_")) + DateTime.ToString(TEXT("%Y.%m.%d-%H.%M.%S.%sZ"))
49 Объявляет — const bool bAbsoluteFileName = !FPaths::IsRelative(Filename);
50 Объявляет — FString FileName = bAbsoluteFileName ? Filename : FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() / FString("PixCaptures") / Filename);
51 Записывает в FileName значение FPaths::SetExtension(FileName, "wpix")
52 Вызывает FPaths::MakePlatformFilename(FileName)
53 Возвращает FileName
```

<a id="sym-153218"></a>

## Impl::FPixGraphicsAnalysisInterface::FPixGraphicsAnalysisInterface

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 63 · function

```
Impl::FPixGraphicsAnalysisInterface::FPixGraphicsAnalysisInterface()
```

AST · строки 63–79

```
65 Записывает в WinPixGpuCapturerHandle значение FPlatformProcess::GetDllHandle(L"WinPixGpuCapturer.dll")
67 Если (!WinPixGpuCapturerHandle)
69   Если (FParse::Param(FCommandLine::Get(), TEXT("attachPIX")))
71     Записывает в WinPixGpuCapturerHandle значение PIXLoadLatestWinPixGpuCapturerLibrary()
75 Если (WinPixGpuCapturerHandle)
77   Вызывает PIXSetHUDOptions(PIX_HUD_SHOW_ON_NO_WINDOWS)
```

<a id="sym-153219"></a>

## Impl::FPixGraphicsAnalysisInterface::IsValid

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 81 · function

```
bool Impl::FPixGraphicsAnalysisInterface::IsValid()
```

Результат определяет оператор != для левого операнда WinPixGpuCapturerHandle и правого операнда nullptr.

AST · строки 81–84

```
83 Возвращает WinPixGpuCapturerHandle != nullptr
```

<a id="sym-153220"></a>

## Impl::FPixGraphicsAnalysisInterface::IsAttached

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 86 · function

```
bool Impl::FPixGraphicsAnalysisInterface::IsAttached()
```

AST · строки 86–89

```
88 Возвращает WinPixGpuCapturerHandle != nullptr && PIXIsAttachedForGpuCapture()
```

<a id="sym-153221"></a>

## Impl::FPixGraphicsAnalysisInterface::BeginCapture

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 91 · function

```
void Impl::FPixGraphicsAnalysisInterface::BeginCapture(HWND WindowHandle,const FString & DestFileName)
```

AST · строки 91–104

```
93 Если (WinPixGpuCapturerHandle)
95   Вызывает PIXSetTargetWindow(WindowHandle)
97   Объявляет — const FString CapturePath = MakeWinPixCaptureFilePath(DestFileName);
99   Объявляет — PIXCaptureParameters Parameters{};
100   Записывает в Parameters.GpuCaptureParameters.FileName значение *CapturePath
102   Вызывает PIXBeginCapture2(PIX_CAPTURE_GPU, &Parameters)
```

<a id="sym-153222"></a>

## Impl::FPixGraphicsAnalysisInterface::EndCapture

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 106 · function

```
void Impl::FPixGraphicsAnalysisInterface::EndCapture()
```

AST · строки 106–112

```
108 Если (WinPixGpuCapturerHandle)
110   Вызывает PIXEndCapture(0)
```

<a id="sym-153223"></a>

## Impl::FPixGraphicsAnalysisInterface::OpenCapture

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 114 · function

```
void Impl::FPixGraphicsAnalysisInterface::OpenCapture(const FString & FileName)
```

AST · строки 114–120

```
116 Если (WinPixGpuCapturerHandle)
118   Вызывает PIXOpenCaptureInUI(*FileName)
```

<a id="sym-153224"></a>

## Impl::FPixDummyInputDevice::FPixDummyInputDevice

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 131 · function

```
Impl::FPixDummyInputDevice::FPixDummyInputDevice(FPixWinPluginModule * InModule)
```

AST · строки 131–134

```
132 Инициализирует — : Module(InModule)
133 Пустое тело функции.
```

<a id="sym-153225"></a>

## Impl::FPixDummyInputDevice::Tick

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 136 · function

```
void Impl::FPixDummyInputDevice::Tick(float DeltaTime)
```

AST · строки 136–142

```
138 Если (ensure(Module != nullptr))
140   Вызывает Module->Tick(DeltaTime)
```

<a id="sym-153226"></a>

## Impl::FPixDummyInputDevice::SendControllerEvents

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 144 · function

```
void Impl::FPixDummyInputDevice::SendControllerEvents()
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-153227"></a>

## Impl::FPixDummyInputDevice::SetMessageHandler

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 145 · function

```
void Impl::FPixDummyInputDevice::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-153228"></a>

## Impl::FPixDummyInputDevice::Exec

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 146 · function

```
bool Impl::FPixDummyInputDevice::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 146–146

```
146 Возвращает (false)
```

<a id="sym-153229"></a>

## Impl::FPixDummyInputDevice::SetChannelValue

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 147 · function

```
void Impl::FPixDummyInputDevice::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-153230"></a>

## Impl::FPixDummyInputDevice::SetChannelValues

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 148 · function

```
void Impl::FPixDummyInputDevice::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-153231"></a>

## FPixWinPluginModule::StartupModule

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 155 · function

```
void FPixWinPluginModule::StartupModule()
```

AST с фрагментами · строки 155–186

```
157 Ветка препроцессора — #if PIX_PLUGIN_ENABLED
158   Записывает в PixGraphicsAnalysisInterface значение new Impl::FPixGraphicsAnalysisInterface()
159   Если (PixGraphicsAnalysisInterface->IsValid())
161     Объявляет — FString CapturePath = FPaths::ProjectSavedDir() / TEXT("PixCaptures");
162     Если (!IFileManager::Get().DirectoryExists(*CapturePath))
164       Вызывает IFileManager::Get().MakeDirectory(*CapturePath, true)
168     Вызывает IModularFeatures::Get().RegisterModularFeature(IRenderCaptureProvider::GetModularFeatureName(), (IRenderCaptureProvider*)this)
169     Вызывает IModularFeatures::Get().RegisterModularFeature(IInputDeviceModule::GetModularFeatureName(), (IInputDeviceModule*)this)
172     Записывает в ConsoleCommandCaptureFrame значение new FAutoConsoleCommand( TEXT("pix.GpuCaptureFrame"), TEXT("Captures the rendering commands of the next frame."), FConsoleCommandDelegate::CreateRaw(this, &FPixWinPluginModule::CaptureFrame))
177     Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FPixWinPluginModule::OnPostEngineInit)
179     Вызывает UE_LOGF(PixWinPlugin, Log, "PIX capture plugin is ready!")
181   Фрагмент с неоднозначным синтаксисом — else
184 Вызывает UE_LOGF(PixWinPlugin, Log, "PIX capture plugin failed to initialize! Check that the process is launched from PIX.")
```

<a id="sym-153232"></a>

## FPixWinPluginModule::ShutdownModule

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 188 · function

```
void FPixWinPluginModule::ShutdownModule()
```

AST · строки 188–204

```
190 Ветка препроцессора — #if PIX_PLUGIN_ENABLED
191   Операция — delete PixGraphicsAnalysisInterface
192   Записывает в PixGraphicsAnalysisInterface значение nullptr
193   Операция — delete ConsoleCommandCaptureFrame
194   Записывает в ConsoleCommandCaptureFrame значение nullptr
196   Вызывает IModularFeatures::Get().UnregisterModularFeature(IRenderCaptureProvider::GetModularFeatureName(), (IRenderCaptureProvider*)this)
197   Вызывает IModularFeatures::Get().UnregisterModularFeature(IInputDeviceModule::GetModularFeatureName(), (IInputDeviceModule*)this)
199   Ветка препроцессора — #if WITH_EDITOR
200     Вызывает EditorExtension.Reset()
```

<a id="sym-153233"></a>

## FPixWinPluginModule::CreateInputDevice

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 206 · function

```
TSharedPtr<IInputDevice> FPixWinPluginModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 206–210

```
208 Вызывает UE_LOGF(PixWinPlugin, Log, "Creating dummy input device (for intercepting engine ticks)")
209 Возвращает MakeShared<Impl::FPixDummyInputDevice>(this)
```

<a id="sym-153234"></a>

## FPixWinPluginModule::CaptureFrame

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 212 · function

```
void FPixWinPluginModule::CaptureFrame(FViewport * InViewport,uint32 InFlags,const FString & InDestFileName)
```

AST · строки 212–218

```
214 Если (!bEndCaptureNextTick)
216   Вызывает DoFrameCaptureCurrentViewport(InViewport, InFlags, InDestFileName)
```

<a id="sym-153235"></a>

## FPixWinPluginModule::BeginCapture

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 220 · function

```
void FPixWinPluginModule::BeginCapture(FRHICommandListImmediate * InRHICommandList,uint32 InFlags,const FString & InDestFileName)
```

AST · строки 220–231

```
222 Ветка препроцессора — #if PIX_PLUGIN_ENABLED
223   Записывает в CurrentCaptureDestFileName значение MakeWinPixCaptureFilePath(InDestFileName)
224   Записывает в CurrentCaptureFlags значение InFlags
225   Вызывает InRHICommandList->SubmitAndBlockUntilGPUIdle()
226   Вызывает InRHICommandList->EnqueueLambda([Pix = PixGraphicsAnalysisInterface, DestFileName = CurrentCaptureDestFileName](FRHICommandListImmediate& RHICommandList) { Pix->BeginCapture(nullptr, DestFileName); })
```

<a id="sym-153236"></a>

## FPixWinPluginModule::BeginCapture::__anon8d3fcc140102

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 227 · function

```
FPixWinPluginModule::BeginCapture::__anon8d3fcc140102(FRHICommandListImmediate& RHICommandList)
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — [Pix = PixGraphicsAnalysisInterface, DestFileName = CurrentCaptureDestFileName]
228 Вызывает Pix->BeginCapture(nullptr, DestFileName)
```

<a id="sym-153237"></a>

## FPixWinPluginModule::EndCapture

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 233 · function

```
void FPixWinPluginModule::EndCapture(FRHICommandListImmediate * InRHICommandList)
```

AST · строки 233–253

```
235 Ветка препроцессора — #if PIX_PLUGIN_ENABLED
236   Вызывает InRHICommandList->SubmitAndBlockUntilGPUIdle()
237   Вызывает InRHICommandList->EnqueueLambda( [Pix = PixGraphicsAnalysisInterface, Flags = CurrentCaptureFlags, DestFileName = MoveTemp(CurrentCaptureDestFileName)](FRHICommandListImmediate& RHICommandList) { Pix->EndCapture(); // If we're already attached, don't open a new PIX instance if ((Flags & IRenderCaptureProvider::ECaptureFlags_Launch) && !Pix->IsAttached()) { Pix->OpenCapture(DestFileName); } })
250   Записывает в CurrentCaptureFlags значение 0u
251   Вызывает CurrentCaptureDestFileName.Empty()
```

<a id="sym-153238"></a>

## FPixWinPluginModule::EndCapture::__anon8d3fcc140202

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 241 · function

```
FPixWinPluginModule::EndCapture::__anon8d3fcc140202(FRHICommandListImmediate& RHICommandList)
```

Лямбда AST · строки 241–249

```
238 Захват лямбды — [Pix = PixGraphicsAnalysisInterface, Flags = CurrentCaptureFlags, DestFileName = MoveTemp(CurrentCaptureDestFileName)]
242 Вызывает Pix->EndCapture()
245 Если ((Flags & IRenderCaptureProvider::ECaptureFlags_Launch) && !Pix->IsAttached())
247   Вызывает Pix->OpenCapture(DestFileName)
```

<a id="sym-153239"></a>

## FPixWinPluginModule::OnPostEngineInit

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 255 · function

```
void FPixWinPluginModule::OnPostEngineInit()
```

AST · строки 255–263

```
257 Ветка препроцессора — #if WITH_EDITOR
258   Если (FSlateApplication::IsInitialized() && !IsRunningCommandlet())
260     Записывает в EditorExtension значение MakeShared<FPixWinPluginEditorExtension>(this)
```

<a id="sym-153240"></a>

## FPixWinPluginModule::Tick

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 265 · function

```
void FPixWinPluginModule::Tick(float DeltaTime)
```

AST · строки 265–296

```
267 Ветка препроцессора — #if PIX_PLUGIN_ENABLED
268   Объявляет — const bool bNewCurrentlyAttached = PixGraphicsAnalysisInterface && PixGraphicsAnalysisInterface->IsAttached();
269   Если (bNewCurrentlyAttached != bCurrentlyAttached)
272     Если (bNewCurrentlyAttached)
274       Вызывает FDynamicRHI::EnableIdealGPUCaptureOptions(true)
277     Записывает в bCurrentlyAttached значение bNewCurrentlyAttached
280   Если (bBeginCaptureNextTick)
283     Записывает в bBeginCaptureNextTick значение false
284     Записывает в bEndCaptureNextTick значение true
286     Вызывает BeginFrameCapture(nullptr, FString())
288   Иначе
288     Если (bEndCaptureNextTick)
291       Записывает в bEndCaptureNextTick значение false
293       Вызывает EndFrameCapture(0, FString())
```

<a id="sym-153241"></a>

## FPixWinPluginModule::DoFrameCaptureCurrentViewport

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 298 · function

```
void FPixWinPluginModule::DoFrameCaptureCurrentViewport(FViewport * InViewport,uint32 InFlags,const FString & InDestFileName)
```

AST · строки 298–342

```
300 Ветка препроцессора — #if PIX_PLUGIN_ENABLED
302   Объявляет — FViewport* Viewport = InViewport;
304   Вызывает check(GEngine)
305   Если (!Viewport && GEngine->GameViewport)
307     Вызывает check(GEngine->GameViewport->Viewport)
308     Если (GEngine->GameViewport->Viewport->HasFocus())
310       Записывает в Viewport значение GEngine->GameViewport->Viewport
314   Ветка препроцессора — #if WITH_EDITOR
315     Если (!Viewport && GEditor)
321       Записывает в Viewport значение GEditor->GetActiveViewport()
322       Если (!Viewport)
324         Объявляет — const TArray<class FEditorViewportClient*>& ViewportClients = GEditor->GetAllViewportClients();
325         Если (ViewportClients.Num() > 0)
327           Записывает в Viewport значение ViewportClients[0]->Viewport
333   Объявляет — const FString DestFileName = MakeWinPixCaptureFilePath(InDestFileName);
335   Вызывает check(Viewport)
336   Вызывает BeginFrameCapture(Viewport->GetWindow(), DestFileName)
338   Вызывает Viewport->Draw(true)
340   Вызывает EndFrameCapture(InFlags, DestFileName)
```

<a id="sym-153242"></a>

## FPixWinPluginModule::BeginFrameCapture

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 344 · function

```
void FPixWinPluginModule::BeginFrameCapture(void * HWnd,const FString & DestFileName)
```

AST · строки 344–361

```
346 Ветка препроцессора — #if PIX_PLUGIN_ENABLED
347   Вызывает UE_LOGF(PixWinPlugin, Log, "Capturing a frame in PIX")
349   Объявляет — Impl::FPixGraphicsAnalysisInterface* Pix = PixGraphicsAnalysisInterface;
350   Объявляет — HWND WindowHandle = HWnd ? (HWND)HWnd : GetActiveWindow();
352   Вызывает ENQUEUE_RENDER_COMMAND(PixWinBeginFrameCapture)( [Pix, WindowHandle, DestFileName](FRHICommandListImmediate& RHICommandList) { if (Pix && Pix->IsValid()) { Pix->BeginCapture(WindowHandle, FString()); } })
```

<a id="sym-153243"></a>

## FPixWinPluginModule::BeginFrameCapture::__anon8d3fcc140302

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 354 · function

```
FPixWinPluginModule::BeginFrameCapture::__anon8d3fcc140302(FRHICommandListImmediate& RHICommandList)
```

Лямбда AST · строки 354–359

```
353 Захват лямбды — [Pix, WindowHandle, DestFileName]
355 Если (Pix && Pix->IsValid())
357   Вызывает Pix->BeginCapture(WindowHandle, FString())
```

<a id="sym-153244"></a>

## FPixWinPluginModule::EndFrameCapture

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 363 · function

```
void FPixWinPluginModule::EndFrameCapture(uint32 InFlags,const FString & DestFileName)
```

AST · строки 363–383

```
365 Ветка препроцессора — #if PIX_PLUGIN_ENABLED
366   Объявляет — Impl::FPixGraphicsAnalysisInterface* Pix = PixGraphicsAnalysisInterface;
367   Вызывает ENQUEUE_RENDER_COMMAND(PixWinEndFrameCapture)( [Pix, InFlags, DestFileName](FRHICommandListImmediate& RHICommandList) { if (Pix && Pix->IsValid()) { RHICommandList.SubmitAndBlockUntilGPUIdle(); Pix->EndCapture(); // If we're already attached, don't open a new PIX instance if ((InFlags & IRenderCaptureProvider::ECaptureFlags_Launch) && !Pix->IsAttached()) { Pix->OpenCapture(DestFileName); } } })
```

<a id="sym-153245"></a>

## FPixWinPluginModule::EndFrameCapture::__anon8d3fcc140402

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.cpp, строка 369 · function

```
FPixWinPluginModule::EndFrameCapture::__anon8d3fcc140402(FRHICommandListImmediate& RHICommandList)
```

Лямбда AST · строки 369–381

```
368 Захват лямбды — [Pix, InFlags, DestFileName]
370 Если (Pix && Pix->IsValid())
372   Вызывает RHICommandList.SubmitAndBlockUntilGPUIdle()
373   Вызывает Pix->EndCapture()
376   Если ((InFlags & IRenderCaptureProvider::ECaptureFlags_Launch) && !Pix->IsAttached())
378     Вызывает Pix->OpenCapture(DestFileName)
```

<a id="sym-153246"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(PixWinPlugin,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-153247"></a>

## FPixWinPluginModule::CaptureFrame

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.h, строка 24 · prototype

```
void FPixWinPluginModule::CaptureFrame(FViewport * InViewport,uint32 InFlags,const FString & InDestFileName)
```

[Разбор связанной реализации](symbols-0154.md#sym-153234)

Комментарий исходника

```
Begin IRenderCaptureProvider interface.
```

<a id="sym-153248"></a>

## FPixWinPluginModule::BeginCapture

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.h, строка 25 · prototype

```
void FPixWinPluginModule::BeginCapture(FRHICommandListImmediate * InRHICommandList,uint32 InFlags,const FString & InDestFileName)
```

[Разбор связанной реализации](symbols-0154.md#sym-153235)

<a id="sym-153249"></a>

## FPixWinPluginModule::EndCapture

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.h, строка 26 · prototype

```
void FPixWinPluginModule::EndCapture(FRHICommandListImmediate * InRHICommandList)
```

[Разбор связанной реализации](symbols-0154.md#sym-153237)

<a id="sym-153250"></a>

## FPixWinPluginModule::StartupModule

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.h, строка 31 · prototype

```
void FPixWinPluginModule::StartupModule()
```

[Разбор связанной реализации](symbols-0154.md#sym-153231)

Комментарий исходника

```
Begin IModuleInterface interface.
```

<a id="sym-153251"></a>

## FPixWinPluginModule::ShutdownModule

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.h, строка 32 · prototype

```
void FPixWinPluginModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0154.md#sym-153232)

<a id="sym-153252"></a>

## FPixWinPluginModule::CreateInputDevice

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.h, строка 36 · prototype

```
TSharedPtr<IInputDevice> FPixWinPluginModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0154.md#sym-153233)

Комментарий исходника

```
Begin IInputDeviceModule interface.
```

<a id="sym-153253"></a>

## FPixWinPluginModule::OnPostEngineInit

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.h, строка 40 · prototype

```
void FPixWinPluginModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0154.md#sym-153239)

<a id="sym-153254"></a>

## FPixWinPluginModule::Tick

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.h, строка 43 · prototype

```
void FPixWinPluginModule::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0154.md#sym-153240)

Комментарий исходника

```
Tick to handle full frame capture events.
```

<a id="sym-153255"></a>

## FPixWinPluginModule::DoFrameCaptureCurrentViewport

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.h, строка 45 · prototype

```
void FPixWinPluginModule::DoFrameCaptureCurrentViewport(FViewport * InViewport,uint32 InFlags,const FString & InDestFileName)
```

[Разбор связанной реализации](symbols-0154.md#sym-153241)

<a id="sym-153256"></a>

## FPixWinPluginModule::BeginFrameCapture

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.h, строка 47 · prototype

```
void FPixWinPluginModule::BeginFrameCapture(void * HWnd,const FString & DestFileName)
```

[Разбор связанной реализации](symbols-0154.md#sym-153242)

<a id="sym-153257"></a>

## FPixWinPluginModule::EndFrameCapture

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.h, строка 48 · prototype

```
void FPixWinPluginModule::EndFrameCapture(uint32 InFlags,const FString & DestFileName)
```

[Разбор связанной реализации](symbols-0154.md#sym-153244)

<a id="sym-153258"></a>

## FPixWinPluginModule::CaptureFrame

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginModule.h, строка 51 · function

```
void FPixWinPluginModule::CaptureFrame()
```

AST · строки 51–51

```
51 Возвращает CaptureFrame(nullptr, 0, FString())
```

<a id="sym-153259"></a>

## FPixWinPluginStyle::InContent

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginStyle.cpp, строка 11 · function

```
FString FPixWinPluginStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 11–17

```
13 Объявляет — TSharedPtr<IPlugin> ThisPlugin = IPluginManager::Get().FindPlugin(TEXT("PixWinPlugin"));
14 Вызывает check(ThisPlugin.IsValid())
15 Объявляет — static FString ContentDir = ThisPlugin->GetBaseDir() / TEXT("Resources");
16 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-153260"></a>

## FPixWinPluginStyle::Get

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginStyle.cpp, строка 20 · function

```
TSharedPtr<class ISlateStyle> FPixWinPluginStyle::Get()
```

AST · строки 20–20

```
20 Возвращает StyleSet
```

<a id="sym-153261"></a>

## FPixWinPluginStyle::Initialize

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginStyle.cpp, строка 22 · function

```
void FPixWinPluginStyle::Initialize()
```

AST · строки 22–50

```
25 Если (StyleSet.IsValid())
27   Завершает вызов без значения
30 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet("PixWinPluginStyle"))
32 Объявляет — FString ProjectResourceDir = FPaths::ProjectPluginsDir() / TEXT("PixWinPlugin") / TEXT("Resources");
33 Объявляет — FString EngineResourceDir = FPaths::EnginePluginsDir() / TEXT("PixWinPlugin") / TEXT("Resources");
35 Если (IFileManager::Get().DirectoryExists(*ProjectResourceDir))
37   Вызывает StyleSet->SetContentRoot(ProjectResourceDir)
38   Вызывает StyleSet->SetCoreContentRoot(ProjectResourceDir)
40 Иначе
42   Вызывает StyleSet->SetContentRoot(EngineResourceDir)
43   Вызывает StyleSet->SetCoreContentRoot(EngineResourceDir)
46 Вызывает StyleSet->Set("PixWinPlugin.Icon", new FSlateImageBrush(FPixWinPluginStyle::InContent("Icon40", ".png"), FVector2D(40.0f, 40.0f)))
47 Вызывает StyleSet->Set("PixWinPlugin.CaptureFrame", new FSlateImageBrush(FPixWinPluginStyle::InContent("ViewportIcon16", ".png"), FVector2D(16.0f, 16.0f)))
49 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-153262"></a>

## FPixWinPluginStyle::Shutdown

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginStyle.cpp, строка 52 · function

```
void FPixWinPluginStyle::Shutdown()
```

AST · строки 52–60

```
54 Если (StyleSet.IsValid())
56   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
57   Вызывает ensure(StyleSet.IsUnique())
58   Вызывает StyleSet.Reset()
```

<a id="sym-153263"></a>

## FPixWinPluginStyle::Initialize

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginStyle.h, строка 12 · prototype

```
void FPixWinPluginStyle::Initialize()
```

[Разбор связанной реализации](symbols-0154.md#sym-153261)

<a id="sym-153264"></a>

## FPixWinPluginStyle::Shutdown

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginStyle.h, строка 13 · prototype

```
void FPixWinPluginStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0154.md#sym-153262)

<a id="sym-153265"></a>

## FPixWinPluginStyle::Get

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginStyle.h, строка 14 · prototype

```
TSharedPtr<class ISlateStyle> FPixWinPluginStyle::Get()
```

[Разбор связанной реализации](symbols-0154.md#sym-153260)

<a id="sym-153266"></a>

## FPixWinPluginStyle::InContent

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/PixWinPluginStyle.h, строка 17 · prototype

```
FString FPixWinPluginStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0154.md#sym-153259)

<a id="sym-153267"></a>

## FPixWinPluginEditorExtension::FPixWinPluginEditorExtension

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/SPixWinPluginEditorExtension.cpp, строка 29 · function

```
FPixWinPluginEditorExtension::FPixWinPluginEditorExtension(FPixWinPluginModule * ThePlugin)
```

Передаёт управление Initialize с аргументами ThePlugin. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Initialize(ThePlugin)
```

<a id="sym-153268"></a>

## FPixWinPluginEditorExtension::~FPixWinPluginEditorExtension

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/SPixWinPluginEditorExtension.cpp, строка 34 · function

```
FPixWinPluginEditorExtension::~FPixWinPluginEditorExtension()
```

AST · строки 34–39

```
36 Вызывает FPixWinPluginStyle::Shutdown()
37 Вызывает FPixWinPluginCommands::Unregister()
38 Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-153269"></a>

## FPixWinPluginEditorExtension::Initialize

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/SPixWinPluginEditorExtension.cpp, строка 41 · function

```
void FPixWinPluginEditorExtension::Initialize(FPixWinPluginModule * ThePlugin)
```

AST · строки 41–83

```
43 Если (GUsingNullRHI)
45   Вызывает UE_LOGF(PixWinPlugin, Display, "PixWin Plugin will not be loaded because a Null RHI (Cook Server, perhaps) is being used.")
46   Завершает вызов без значения
50 Вызывает check(!IsRunningCommandlet())
52 Вызывает FPixWinPluginStyle::Initialize()
53 Вызывает FPixWinPluginCommands::Register()
55 Ветка препроцессора — #if WITH_EDITOR
56   Если (!IsRunningGame())
58     Объявляет — FToolMenuOwnerScoped ScopedOwner(this);
60     Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.ViewportToolbar");
62     Объявляет — FToolMenuSection& RightSection = Menu->FindOrAddSection("Right");
63     Объявляет — FToolMenuEntry& Entry = RightSection.AddMenuEntry("PixWinCaptureFrame", FPixWinPluginCommands::Get().CaptureFrame);
64     Записывает в Entry.ToolBarData.LabelOverride значение FText::GetEmpty()
65     Записывает в Entry.InsertPosition.Position значение EToolMenuInsertType::First
70 Если (GEditor != nullptr)
72   Вызывает check(FPlayWorldCommands::GlobalPlayWorldActions.IsValid())
75   Вызывает FPlayWorldCommands::GlobalPlayWorldActions->MapAction(FPixWinPluginCommands::Get().CaptureFrame, FExecuteAction::CreateLambda([]() { FPixWinPluginModule& PluginModule = FModuleManager::GetModuleChecked<FPixWinPluginModule>("PixWinPlugin"); PluginModule.CaptureFrame(nullptr, IRenderCaptureProvider::ECaptureFlags_Launch, FString()); }), FCanExecuteAction())
```

<a id="sym-153270"></a>

## FPixWinPluginEditorExtension::Initialize::__anon7276fd050102

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/SPixWinPluginEditorExtension.cpp, строка 77 · function

```
FPixWinPluginEditorExtension::Initialize::__anon7276fd050102()
```

Лямбда AST · строки 77–80

```
76 Захват лямбды — []
78 Объявляет — FPixWinPluginModule& PluginModule = FModuleManager::GetModuleChecked<FPixWinPluginModule>("PixWinPlugin");
79 Вызывает PluginModule.CaptureFrame(nullptr, IRenderCaptureProvider::ECaptureFlags_Launch, FString())
```

<a id="sym-153271"></a>

## FPixWinPluginEditorExtension::FPixWinPluginEditorExtension

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/SPixWinPluginEditorExtension.h, строка 18 · prototype

```
FPixWinPluginEditorExtension::FPixWinPluginEditorExtension(FPixWinPluginModule * ThePlugin)
```

[Разбор связанной реализации](symbols-0154.md#sym-153267)

<a id="sym-153272"></a>

## FPixWinPluginEditorExtension::~FPixWinPluginEditorExtension

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/SPixWinPluginEditorExtension.h, строка 19 · prototype

```
FPixWinPluginEditorExtension::~FPixWinPluginEditorExtension()
```

[Разбор связанной реализации](symbols-0154.md#sym-153268)

<a id="sym-153273"></a>

## FPixWinPluginEditorExtension::Initialize

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Private/SPixWinPluginEditorExtension.h, строка 22 · prototype

```
void FPixWinPluginEditorExtension::Initialize(FPixWinPluginModule * ThePlugin)
```

[Разбор связанной реализации](symbols-0154.md#sym-153269)

<a id="sym-153274"></a>

## IPixWinPlugin::Get

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Public/IPixWinPlugin.h, строка 13 · function

```
IPixWinPlugin & IPixWinPlugin::Get()
```

Границы Ctags · строки 13–16

```
15 Возвращает FModuleManager::LoadModuleChecked<IPixWinPlugin>("PixWinPlugin")
```

<a id="sym-153275"></a>

## IPixWinPlugin::IsAvailable

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/Public/IPixWinPlugin.h, строка 18 · function

```
bool IPixWinPlugin::IsAvailable()
```

AST · строки 18–21

```
20 Возвращает FModuleManager::Get().IsModuleLoaded("PixWinPlugin")
```

<a id="sym-153276"></a>

## IPlasticSourceControlWorker::RegisterWorkers

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/IPlasticSourceControlWorker.h, строка 13 · prototype

```
void IPlasticSourceControlWorker::RegisterWorkers(FPlasticSourceControlProvider & PlasticSourceControlProvider)
```

[Разбор связанной реализации](symbols-0154.md#sym-153500)

Комментарий исходника

```
Implemented in PlasticSourceControlOperations.cpp with all the code for the workers
```

<a id="sym-153277"></a>

## IPlasticSourceControlWorker::IPlasticSourceControlWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/IPlasticSourceControlWorker.h, строка 16 · function

```
IPlasticSourceControlWorker::IPlasticSourceControlWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 16–19

```
17 Инициализирует — : PlasticSourceControlProvider(InSourceControlProvider)
18 Пустое тело функции.
```

<a id="sym-153278"></a>

## IPlasticSourceControlWorker::~IPlasticSourceControlWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/IPlasticSourceControlWorker.h, строка 21 · prototype

```
IPlasticSourceControlWorker::~IPlasticSourceControlWorker()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153279"></a>

## IPlasticSourceControlWorker::GetProvider

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/IPlasticSourceControlWorker.h, строка 23 · function

```
FPlasticSourceControlProvider & IPlasticSourceControlWorker::GetProvider()
```

Границы Ctags · строки 23–26

```
25 Возвращает PlasticSourceControlProvider
```

<a id="sym-153280"></a>

## IPlasticSourceControlWorker::GetProvider

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/IPlasticSourceControlWorker.h, строка 28 · function

```
const FPlasticSourceControlProvider & IPlasticSourceControlWorker::GetProvider() const
```

Границы Ctags · строки 28–31

```
30 Возвращает PlasticSourceControlProvider
```

<a id="sym-153281"></a>

## IPlasticSourceControlWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/IPlasticSourceControlWorker.h, строка 36 · prototype

```
FName IPlasticSourceControlWorker::GetName() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-153282"></a>

## IPlasticSourceControlWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/IPlasticSourceControlWorker.h, строка 41 · prototype

```
bool IPlasticSourceControlWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-153283"></a>

## IPlasticSourceControlWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/IPlasticSourceControlWorker.h, строка 47 · prototype

```
bool IPlasticSourceControlWorker::UpdateStates()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-153284"></a>

## FNotification::DisplayInProgress

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.cpp, строка 18 · function

```
void FNotification::DisplayInProgress(const FText & InOperationInProgressString)
```

AST · строки 18–32

```
20 Если (!OperationInProgress.IsValid())
22   Объявляет — FNotificationInfo Info(InOperationInProgressString);
23   Записывает в Info.bFireAndForget значение false
24   Записывает в Info.ExpireDuration значение 0.0f
25   Записывает в Info.FadeOutDuration значение 1.0f
26   Записывает в OperationInProgress значение FSlateNotificationManager::Get().AddNotification(Info)
27   Если (OperationInProgress.IsValid())
29     Вызывает OperationInProgress.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-153285"></a>

## FNotification::RemoveInProgress

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.cpp, строка 35 · function

```
void FNotification::RemoveInProgress()
```

AST · строки 35–42

```
37 Если (OperationInProgress.IsValid())
39   Вызывает OperationInProgress.Pin()->ExpireAndFadeout()
40   Вызывает OperationInProgress.Reset()
```

<a id="sym-153286"></a>

## AddOrQueueNotification

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.cpp, строка 45 · function

```
void AddOrQueueNotification(FNotificationInfo * Info)
```

AST · строки 45–58

```
49 Если (IsInGameThread())
51   Вызывает FSlateNotificationManager::Get().AddNotification(*Info)
52   Операция — delete Info
54 Иначе
56   Вызывает FSlateNotificationManager::Get().QueueNotification(Info)
```

<a id="sym-153287"></a>

## FNotification::DisplayResult

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.cpp, строка 60 · function

```
void FNotification::DisplayResult(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 60–63

```
62 Вызывает DisplayResult(StaticCastSharedRef<FSourceControlOperationBase>(InOperation).Get(), InResult)
```

<a id="sym-153288"></a>

## FNotification::DisplayResult

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.cpp, строка 65 · function

```
void FNotification::DisplayResult(const FSourceControlOperationBase & InOperation,ECommandResult::Type InResult)
```

AST · строки 65–75

```
67 Если (InResult == ECommandResult::Succeeded)
69   Вызывает FNotification::DisplaySuccess(InOperation)
71 Иначе
73   Вызывает FNotification::DisplayFailure(InOperation)
```

<a id="sym-153289"></a>

## FNotification::DisplaySuccess

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.cpp, строка 78 · function

```
void FNotification::DisplaySuccess(const FSourceControlOperationBase & InOperation)
```

AST · строки 78–94

```
80 Если (InOperation.GetResultInfo().InfoMessages.Num() > 0)
83   Вызывает DisplaySuccess(InOperation.GetResultInfo().InfoMessages.Last())
85 Иначе
87   Объявляет — const FText NotificationText = FText::Format( LOCTEXT("PlasticSourceControlOperation_Success", "{0} operation was successful."), FText::FromName(InOperation.GetName()) );
92   Вызывает DisplaySuccess(NotificationText)
```

<a id="sym-153290"></a>

## FNotification::DisplaySuccess

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.cpp, строка 96 · function

```
void FNotification::DisplaySuccess(const FText & InNotificationText)
```

AST · строки 96–106

```
98 Объявляет — FNotificationInfo* Info = new FNotificationInfo(InNotificationText);
99 Записывает в Info->ExpireDuration значение 3.0f
100 Записывает в Info->bFireAndForget значение true
101 Записывает в Info->bUseSuccessFailIcons значение true
102 Записывает в Info->Image значение FAppStyle::GetBrush(TEXT("Icons.SuccessWithColor.Large"))
103 Вызывает AddOrQueueNotification(Info)
105 Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls", *InNotificationText.ToString())
```

<a id="sym-153291"></a>

## FNotification::DisplayFailure

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.cpp, строка 109 · function

```
void FNotification::DisplayFailure(const FSourceControlOperationBase & InOperation)
```

AST · строки 109–131

```
111 Если (InOperation.GetResultInfo().ErrorMessages.Num() > 0)
114   Объявляет — const FText NotificationText = FText::Format( LOCTEXT("PlasticSourceControlOperation_FailureWithMessages", "Error: {0} operation failed!\n{1}"), FText::FromName(InOperation.GetName()), InOperation.GetResultInfo().ErrorMessages.Last() );
120   Вызывает DisplayFailure(NotificationText)
122 Иначе
124   Объявляет — const FText NotificationText = FText::Format( LOCTEXT("PlasticSourceControlOperation_Failure", "Error: {0} operation failed!"), FText::FromName(InOperation.GetName()) );
129   Вызывает DisplayFailure(NotificationText)
```

<a id="sym-153292"></a>

## FNotification::DisplayFailure

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.cpp, строка 133 · function

```
void FNotification::DisplayFailure(const FText & InNotificationText)
```

AST · строки 133–146

```
135 Объявляет — FNotificationInfo* Info = new FNotificationInfo(InNotificationText);
136 Записывает в Info->ExpireDuration значение 10.0f
137 Записывает в Info->bFireAndForget значение true
138 Записывает в Info->bUseSuccessFailIcons значение true
139 Записывает в Info->Image значение FAppStyle::GetBrush(TEXT("Icons.ErrorWithColor.Large"))
141 Записывает в Info->Hyperlink значение FSimpleDelegate::CreateLambda([]() { FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog")); })
142 Записывает в Info->HyperlinkText значение LOCTEXT("ShowOutputLogHyperlink", "Show Output Log")
143 Вызывает AddOrQueueNotification(Info)
145 Вызывает UE_LOGF(LogSourceControl, Error, "%ls", *InNotificationText.ToString())
```

<a id="sym-153293"></a>

## FNotification::DisplayFailure::__anon7fbc0e2f0102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.cpp, строка 141 · function

```
FNotification::DisplayFailure::__anon7fbc0e2f0102()
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — []
141 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog"))
```

<a id="sym-153294"></a>

## FNotification::DisplayInProgress

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.h, строка 17 · prototype

```
void FNotification::DisplayInProgress(const FText & InOperationInProgressString)
```

[Разбор связанной реализации](symbols-0154.md#sym-153284)

Комментарий исходника

```
Create and display (resp. expire and remove) an in-progress notification for a long-running operation
Note: UI main thread only
```

<a id="sym-153295"></a>

## FNotification::RemoveInProgress

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.h, строка 18 · prototype

```
void FNotification::RemoveInProgress()
```

[Разбор связанной реализации](symbols-0154.md#sym-153285)

<a id="sym-153296"></a>

## FNotification::IsInProgress

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.h, строка 20 · function

```
bool FNotification::IsInProgress() const
```

Возвращает результат OperationInProgress.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает OperationInProgress.IsValid()
```

<a id="sym-153297"></a>

## FNotification::DisplayResult

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.h, строка 27 · prototype

```
void FNotification::DisplayResult(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0154.md#sym-153287)

Комментарий исходника

```
Display a short fire-and-forget notification
Note: thread safe methods of queuing a notification from any thread
```

<a id="sym-153298"></a>

## FNotification::DisplayResult

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.h, строка 28 · prototype

```
void FNotification::DisplayResult(const FSourceControlOperationBase & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0154.md#sym-153288)

<a id="sym-153299"></a>

## FNotification::DisplaySuccess

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.h, строка 30 · prototype

```
void FNotification::DisplaySuccess(const FSourceControlOperationBase & InOperation)
```

[Разбор связанной реализации](symbols-0154.md#sym-153289)

<a id="sym-153300"></a>

## FNotification::DisplaySuccess

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.h, строка 31 · prototype

```
void FNotification::DisplaySuccess(const FText & InNotificationText)
```

[Разбор связанной реализации](symbols-0154.md#sym-153290)

<a id="sym-153301"></a>

## FNotification::DisplayFailure

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.h, строка 33 · prototype

```
void FNotification::DisplayFailure(const FSourceControlOperationBase & InOperation)
```

[Разбор связанной реализации](symbols-0154.md#sym-153291)

<a id="sym-153302"></a>

## FNotification::DisplayFailure

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/Notification.h, строка 34 · prototype

```
void FNotification::DisplayFailure(const FText & InNotificationText)
```

[Разбор связанной реализации](symbols-0154.md#sym-153292)

<a id="sym-153303"></a>

## PackageUtils::GetCurrentWorld

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.cpp, строка 17 · function

```
UWorld * PackageUtils::GetCurrentWorld()
```

AST · строки 17–27

```
19 Если (GEditor)
21   Если (UWorld* EditorWorld = GEditor->GetEditorWorldContext().World())
23     Возвращает EditorWorld
26 Возвращает nullptr
```

<a id="sym-153304"></a>

## PackageUtils::AssetDataToFileNames

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.cpp, строка 29 · function

```
TArray<FString> PackageUtils::AssetDataToFileNames(const TArray<FAssetData> & InAssetObjectPaths)
```

AST · строки 29–44

```
31 Объявляет — TArray<FString> FileNames;
32 Вызывает FileNames.Reserve(InAssetObjectPaths.Num())
33 Перебор — for (const FAssetData& AssetObjectPath : InAssetObjectPaths)
36   Если (UPackage* Package = AssetObjectPath.GetPackage())
38     Объявляет — const FString PackageExtension = Package->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension();
39     Объявляет — FString PackageFilename = FPackageName::LongPackageNameToFilename(Package->GetName(), PackageExtension);
40     Вызывает FileNames.Add(MoveTemp(PackageFilename))
43 Возвращает FileNames
```

<a id="sym-153305"></a>

## PackageUtils::SaveDirtyPackages

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.cpp, строка 47 · function

```
bool PackageUtils::SaveDirtyPackages()
```

AST · строки 47–66

```
49 Объявляет — const bool bPromptUserToSave = true;
50 Объявляет — const bool bSaveMapPackages = true;
51 Объявляет — const bool bSaveContentPackages = true;
52 Объявляет — const bool bFastSave = false;
53 Объявляет — const bool bNotifyNoPackagesSaved = false;
54 Объявляет — const bool bCanBeDeclined = true;
55 Объявляет — bool bHadPackagesToSave = false;
57 Объявляет — bool bSaved = FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined, &bHadPackagesToSave);
60 Если (bSaved)
62   Записывает в bSaved значение !FEditorFileUtils::HasDirtyPackages()
65 Возвращает bSaved
```

<a id="sym-153306"></a>

## PackageUtils::ListAllPackages

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.cpp, строка 69 · function

```
TArray<FString> PackageUtils::ListAllPackages()
```

AST · строки 69–74

```
71 Объявляет — TArray<FString> PackageFilePaths;
72 Вызывает FPackageName::FindPackagesInDirectory(PackageFilePaths, FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir()))
73 Возвращает PackageFilePaths
```

<a id="sym-153307"></a>

## PackageUtils::FileNamesToLoadedPackages

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.cpp, строка 78 · function

```
TArray<UPackage * > PackageUtils::FileNamesToLoadedPackages(const TArray<FString> & InFiles)
```

AST · строки 78–97

```
80 Объявляет — TArray<UPackage*> LoadedPackages;
81 Вызывает LoadedPackages.Reserve(InFiles.Num() + 1)
82 Перебор — for (const FString& FilePath : InFiles)
84   Объявляет — FString PackageName;
85   Объявляет — FString FailureReason;
86   Если (FPackageName::TryConvertFilenameToLongPackageName(FilePath, PackageName, &FailureReason))
89     Если (UPackage* Package = FindPackage(nullptr, *PackageName))
91       Вызывает LoadedPackages.Emplace(Package)
96 Возвращает LoadedPackages
```

<a id="sym-153308"></a>

## PackageUtils::UnlinkPackages

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.cpp, строка 101 · function

```
void PackageUtils::UnlinkPackages(const TArray<FString> & InFiles)
```

AST · строки 101–118

```
103 Объявляет — const TArray<UPackage*> LoadedPackages = FileNamesToLoadedPackages(InFiles);
104 Перебор — for (UPackage* Package : LoadedPackages)
107   Если (!Package->IsFullyLoaded())
109     Вызывает FlushAsyncLoading()
110     Вызывает Package->FullyLoad()
112   Вызывает ResetLoaders(Package)
114 Если (LoadedPackages.Num() > 0)
116   Вызывает UE_LOGF(LogSourceControl, Log, "Reseted Loader for %d Packages", LoadedPackages.Num())
```

<a id="sym-153309"></a>

## PackageUtils::UnlinkPackagesInMainThread

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.cpp, строка 121 · function

```
void PackageUtils::UnlinkPackagesInMainThread(const TArray<FString> & InFiles)
```

AST · строки 121–130

```
123 Объявляет — const TSharedRef<TPromise<void>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<void>());
124 Вызывает AsyncTask(ENamedThreads::GameThread, [Promise, InFiles]() { PackageUtils::UnlinkPackages(InFiles); Promise->SetValue(); })
129 Вызывает Promise->GetFuture().Get()
```

<a id="sym-153310"></a>

## PackageUtils::UnlinkPackagesInMainThread::__anone5d932250102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.cpp, строка 125 · function

```
PackageUtils::UnlinkPackagesInMainThread::__anone5d932250102()
```

Лямбда AST · строки 125–128

```
124 Захват лямбды — [Promise, InFiles]
126 Вызывает PackageUtils::UnlinkPackages(InFiles)
127 Вызывает Promise->SetValue()
```

<a id="sym-153311"></a>

## PackageUtils::ListPackagesToReload

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.cpp, строка 132 · function

```
TArray<UPackage * > PackageUtils::ListPackagesToReload(const TArray<FString> & InFiles)
```

AST · строки 132–178

```
134 Объявляет — TArray<UPackage*> LoadedPackages = FileNamesToLoadedPackages(InFiles);
140 Если (UWorld* CurrentWorld = GetCurrentWorld())
142   Объявляет — UPackage* CurrentMapPackage = CurrentWorld->GetOutermost();
145   Объявляет — const FString CurrentMapFileAbsolute = FPaths::ConvertRelativePathToFull(CurrentMapPackage->GetLoadedPath().GetLocalFullPath());
146   Объявляет — const bool bHasCurrentMapBeenUpdated = InFiles.FindByPredicate( [&CurrentMapFileAbsolute](const FString& InFilePath) { return InFilePath.Equals(CurrentMapFileAbsolute, ESearchCase::IgnoreCase); } ) != nullptr;
150   Если (!bHasCurrentMapBeenUpdated)
152     Объявляет — static const FString GamePath = FString("/Game");
153     Объявляет — const FString CurrentMapPath = *CurrentMapPackage->GetName();
154     Объявляет — const FString CurrentMapPathWithoutGamePrefix = CurrentMapPath.RightChop(GamePath.Len());
155     Объявляет — const FString CurrentMapExternalActorPath = FPackagePath::GetExternalActorsFolderName() + CurrentMapPathWithoutGamePrefix;
156     Объявляет — const FString CurrentMapExternalObjectPath = FPackagePath::GetExternalObjectsFolderName() + CurrentMapPathWithoutGamePrefix;
158     Объявляет — bool bNeedReloadCurrentMap = false;
160     Перебор — for (const FString& FilePath : InFiles)
162       Если (FilePath.Contains(CurrentMapExternalActorPath) || FilePath.Contains(CurrentMapExternalObjectPath))
164         Записывает в bNeedReloadCurrentMap значение true
165         Выходит из ближайшего цикла или switch — break;
169     Если (bNeedReloadCurrentMap)
171       Вызывает LoadedPackages.Add(CurrentMapPackage)
172       Вызывает UE_LOGF(LogSourceControl, Log, "Reload: %ls", *CurrentMapPath)
177 Возвращает LoadedPackages
```

<a id="sym-153312"></a>

## PackageUtils::ListPackagesToReload::__anone5d932250202

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.cpp, строка 147 · function

```
PackageUtils::ListPackagesToReload::__anone5d932250202(const FString& InFilePath)
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — [&CurrentMapFileAbsolute]
147 Возвращает InFilePath.Equals(CurrentMapFileAbsolute, ESearchCase::IgnoreCase)
```

<a id="sym-153313"></a>

## PackageUtils::ReloadPackages

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.cpp, строка 182 · function

```
void PackageUtils::ReloadPackages(TArray<UPackage * > & InPackages)
```

AST · строки 182–215

```
184 Вызывает UE_LOGF(LogSourceControl, Verbose, "Reloading %d Packages...", InPackages.Num())
188 Объявляет — TArray<TWeakObjectPtr<UPackage>> PackagesToUnload;
189 Вызывает InPackages.RemoveAll([&](UPackage* InPackage) -> bool { const FString PackageExtension = InPackage->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension(); const FString PackageFilename = FPackageName::LongPackageNameToFilename(InPackage->GetName(), PackageExtension); if (!FPaths::FileExists(PackageFilename)) { PackagesToUnload.Emplace(MakeWeakObjectPtr(InPackage)); return true; // remove package } return false; // keep package })
202 Вызывает UPackageTools::ReloadPackages(InPackages)
205 Объявляет — TArray<UPackage*> PackageRawPtrsToUnload;
206 Перебор — for (TWeakObjectPtr<UPackage>& PackageToUnload : PackagesToUnload)
208   Если (PackageToUnload.IsValid())
210     Вызывает PackageRawPtrsToUnload.Emplace(PackageToUnload.Get())
214 Вызывает UPackageTools::UnloadPackages(PackageRawPtrsToUnload)
```

<a id="sym-153314"></a>

## PackageUtils::ReloadPackages::__anone5d932250302

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.cpp, строка 190 · function

```
bool PackageUtils::ReloadPackages::__anone5d932250302(UPackage* InPackage)
```

Лямбда AST · строки 190–199

```
189 Захват лямбды — [&]
191 Объявляет — const FString PackageExtension = InPackage->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension();
192 Объявляет — const FString PackageFilename = FPackageName::LongPackageNameToFilename(InPackage->GetName(), PackageExtension);
193 Если (!FPaths::FileExists(PackageFilename))
195   Вызывает PackagesToUnload.Emplace(MakeWeakObjectPtr(InPackage))
196   Возвращает true
198 Возвращает false
```

<a id="sym-153315"></a>

## PackageUtils::ReloadPackages

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.cpp, строка 218 · function

```
void PackageUtils::ReloadPackages(const TArray<FString> & InFiles)
```

AST · строки 218–229

```
220 Объявляет — TArray<UPackage*> PackagesToReload = ListPackagesToReload(InFiles);
221 Если (PackagesToReload.Num() > 0)
223   Вызывает ReloadPackages(PackagesToReload)
225 Иначе
227   Вызывает UE_LOGF(LogSourceControl, Verbose, "No package to reload")
```

<a id="sym-153316"></a>

## PackageUtils::ReloadPackagesInMainThread

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.cpp, строка 231 · function

```
void PackageUtils::ReloadPackagesInMainThread(const TArray<FString> & InFiles)
```

AST · строки 231–240

```
233 Объявляет — TSharedRef<TPromise<void>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<void>());
234 Вызывает AsyncTask(ENamedThreads::GameThread, [Promise, InFiles]() { PackageUtils::ReloadPackages(InFiles); Promise->SetValue(); })
239 Вызывает Promise->GetFuture().Get()
```

<a id="sym-153317"></a>

## PackageUtils::ReloadPackagesInMainThread::__anone5d932250402

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.cpp, строка 235 · function

```
PackageUtils::ReloadPackagesInMainThread::__anone5d932250402()
```

Лямбда AST · строки 235–238

```
234 Захват лямбды — [Promise, InFiles]
236 Вызывает PackageUtils::ReloadPackages(InFiles)
237 Вызывает Promise->SetValue()
```

<a id="sym-153318"></a>

## PackageUtils::AssetDataToFileNames

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.h, строка 10 · prototype

```
TArray<FString> PackageUtils::AssetDataToFileNames(const TArray<FAssetData> & InAssetObjectPaths)
```

[Разбор связанной реализации](symbols-0154.md#sym-153304)

<a id="sym-153319"></a>

## PackageUtils::SaveDirtyPackages

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.h, строка 12 · prototype

```
bool PackageUtils::SaveDirtyPackages()
```

[Разбор связанной реализации](symbols-0154.md#sym-153305)

<a id="sym-153320"></a>

## PackageUtils::ListAllPackages

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.h, строка 13 · prototype

```
TArray<FString> PackageUtils::ListAllPackages()
```

[Разбор связанной реализации](symbols-0154.md#sym-153306)

<a id="sym-153321"></a>

## PackageUtils::UnlinkPackages

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.h, строка 15 · prototype

```
void PackageUtils::UnlinkPackages(const TArray<FString> & InFiles)
```

[Разбор связанной реализации](symbols-0154.md#sym-153308)

<a id="sym-153322"></a>

## PackageUtils::UnlinkPackagesInMainThread

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.h, строка 16 · prototype

```
void PackageUtils::UnlinkPackagesInMainThread(const TArray<FString> & InFiles)
```

[Разбор связанной реализации](symbols-0154.md#sym-153309)

<a id="sym-153323"></a>

## PackageUtils::ReloadPackages

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.h, строка 18 · prototype

```
void PackageUtils::ReloadPackages(const TArray<FString> & InFiles)
```

[Разбор связанной реализации](symbols-0154.md#sym-153315)

<a id="sym-153324"></a>

## PackageUtils::ReloadPackagesInMainThread

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PackageUtils.h, строка 19 · prototype

```
void PackageUtils::ReloadPackagesInMainThread(const TArray<FString> & InFiles)
```

[Разбор связанной реализации](symbols-0154.md#sym-153316)

<a id="sym-153325"></a>

## FPlasticSourceControlBranch::PopulateSearchString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlBranch.h, строка 16 · function

```
void FPlasticSourceControlBranch::PopulateSearchString(TArray<FString> & OutStrings) const
```

AST · строки 16–21

```
18 Вызывает OutStrings.Emplace(Name)
19 Вызывает OutStrings.Emplace(CreatedBy)
20 Вызывает OutStrings.Emplace(Comment)
```

<a id="sym-153326"></a>

## FPlasticSourceControlBranchesWindow::Register

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlBranchesWindow.cpp, строка 15 · function

```
void FPlasticSourceControlBranchesWindow::Register()
```

AST · строки 15–21

```
17 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(PlasticSourceControlBranchesWindowTabName, FOnSpawnTab::CreateRaw(this, &FPlasticSourceControlBranchesWindow::OnSpawnTab)) .SetDisplayName(LOCTEXT("PlasticSourceControlBranchesWindowTabTitle", "View Branches")) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Branched"))
```

<a id="sym-153327"></a>

## FPlasticSourceControlBranchesWindow::Unregister

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlBranchesWindow.cpp, строка 23 · function

```
void FPlasticSourceControlBranchesWindow::Unregister()
```

AST · строки 23–26

```
25 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(PlasticSourceControlBranchesWindowTabName)
```

<a id="sym-153328"></a>

## FPlasticSourceControlBranchesWindow::OnSpawnTab

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlBranchesWindow.cpp, строка 28 · function

```
TSharedRef<SDockTab> FPlasticSourceControlBranchesWindow::OnSpawnTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 28–35

```
30 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ CreateBranchesWidget().ToSharedRef() ]
```

<a id="sym-153329"></a>

## FPlasticSourceControlBranchesWindow::OpenTab

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlBranchesWindow.cpp, строка 37 · function

```
void FPlasticSourceControlBranchesWindow::OpenTab()
```

AST · строки 37–40

```
39 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(PlasticSourceControlBranchesWindowTabName)
```

<a id="sym-153330"></a>

## FPlasticSourceControlBranchesWindow::CreateBranchesWidget

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlBranchesWindow.cpp, строка 42 · function

```
TSharedPtr<SWidget> FPlasticSourceControlBranchesWindow::CreateBranchesWidget()
```

Возвращает результат SNew с аргументами SPlasticSourceControlBranchesWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает SNew(SPlasticSourceControlBranchesWidget)
```

<a id="sym-153331"></a>

## FPlasticSourceControlBranchesWindow::Register

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlBranchesWindow.h, строка 11 · prototype

```
void FPlasticSourceControlBranchesWindow::Register()
```

[Разбор связанной реализации](symbols-0154.md#sym-153326)

<a id="sym-153332"></a>

## FPlasticSourceControlBranchesWindow::Unregister

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlBranchesWindow.h, строка 12 · prototype

```
void FPlasticSourceControlBranchesWindow::Unregister()
```

[Разбор связанной реализации](symbols-0154.md#sym-153327)

<a id="sym-153333"></a>

## FPlasticSourceControlBranchesWindow::OpenTab

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlBranchesWindow.h, строка 14 · prototype

```
void FPlasticSourceControlBranchesWindow::OpenTab()
```

[Разбор связанной реализации](symbols-0154.md#sym-153329)

<a id="sym-153334"></a>

## FPlasticSourceControlBranchesWindow::OnSpawnTab

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlBranchesWindow.h, строка 17 · prototype

```
TSharedRef<class SDockTab> FPlasticSourceControlBranchesWindow::OnSpawnTab(const class FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0154.md#sym-153328)

<a id="sym-153335"></a>

## FPlasticSourceControlBranchesWindow::CreateBranchesWidget

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlBranchesWindow.h, строка 19 · prototype

```
TSharedPtr<class SWidget> FPlasticSourceControlBranchesWindow::CreateBranchesWidget()
```

[Разбор связанной реализации](symbols-0154.md#sym-153330)

<a id="sym-153336"></a>

## FPlasticSourceControlChangelist::FPlasticSourceControlChangelist

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelist.h, строка 15 · prototype

```
FPlasticSourceControlChangelist::FPlasticSourceControlChangelist()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153337"></a>

## FPlasticSourceControlChangelist::FPlasticSourceControlChangelist

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelist.h, строка 17 · function

```
FPlasticSourceControlChangelist::FPlasticSourceControlChangelist(FString && InChangelistName,const bool bInInitialized=false)
```

AST · строки 17–21

```
18 Инициализирует — : ChangelistName(MoveTemp(InChangelistName)) , bInitialized(bInInitialized)
20 Пустое тело функции.
```

<a id="sym-153338"></a>

## FPlasticSourceControlChangelist::CanDelete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelist.h, строка 23 · function

```
bool FPlasticSourceControlChangelist::CanDelete() const
```

AST · строки 23–26

```
25 Возвращает !IsDefault()
```

<a id="sym-153339"></a>

## FPlasticSourceControlChangelist::operator ==

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelist.h, строка 28 · function

```
bool FPlasticSourceControlChangelist::operator ==(const FPlasticSourceControlChangelist & InOther) const
```

Результат определяет оператор == для левого операнда ChangelistName и правого операнда InOther.ChangelistName.

AST · строки 28–31

```
30 Возвращает ChangelistName == InOther.ChangelistName
```

<a id="sym-153340"></a>

## FPlasticSourceControlChangelist::operator !=

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelist.h, строка 33 · function

```
bool FPlasticSourceControlChangelist::operator !=(const FPlasticSourceControlChangelist & InOther) const
```

Результат определяет оператор != для левого операнда ChangelistName и правого операнда InOther.ChangelistName.

AST · строки 33–36

```
35 Возвращает ChangelistName != InOther.ChangelistName
```

<a id="sym-153341"></a>

## FPlasticSourceControlChangelist::IsDefault

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelist.h, строка 38 · function

```
bool FPlasticSourceControlChangelist::IsDefault() const
```

Результат определяет оператор == для левого операнда ChangelistName и правого операнда DefaultChangelist.ChangelistName.

AST · строки 38–41

```
40 Возвращает ChangelistName == DefaultChangelist.ChangelistName
```

<a id="sym-153342"></a>

## FPlasticSourceControlChangelist::SetInitialized

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelist.h, строка 43 · function

```
void FPlasticSourceControlChangelist::SetInitialized()
```

Выполняет присваивание bInitialized из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в bInitialized значение true
```

<a id="sym-153343"></a>

## FPlasticSourceControlChangelist::IsInitialized

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelist.h, строка 48 · function

```
bool FPlasticSourceControlChangelist::IsInitialized() const
```

AST · строки 48–51

```
50 Возвращает bInitialized
```

<a id="sym-153344"></a>

## FPlasticSourceControlChangelist::Reset

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelist.h, строка 53 · function

```
void FPlasticSourceControlChangelist::Reset()
```

AST · строки 53–57

```
55 Вызывает ChangelistName.Reset()
56 Записывает в bInitialized значение false
```

<a id="sym-153345"></a>

## GetTypeHash

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelist.h, строка 59 · function

```
uint32 GetTypeHash(const FPlasticSourceControlChangelist & InPlasticChangelist)
```

Возвращает результат GetTypeHash с аргументами InPlasticChangelist.ChangelistName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает GetTypeHash(InPlasticChangelist.ChangelistName)
```

<a id="sym-153346"></a>

## FPlasticSourceControlChangelist::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelist.h, строка 64 · function

```
FString FPlasticSourceControlChangelist::GetName() const
```

AST · строки 64–67

```
66 Возвращает ChangelistName
```

<a id="sym-153347"></a>

## FPlasticSourceControlChangelist::GetIdentifier

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelist.h, строка 69 · function

```
FString FPlasticSourceControlChangelist::GetIdentifier() const
```

AST · строки 69–72

```
71 Возвращает ChangelistName
```

<a id="sym-153348"></a>

## FPlasticSourceControlChangelistState::GetIconName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.cpp, строка 7 · function

```
FName FPlasticSourceControlChangelistState::GetIconName() const
```

AST · строки 7–11

```
10 Возвращает Files.Num() > 0 ? FName("SourceControl.Changelist") : FName("SourceControl.ShelvedCHangelist")
```

<a id="sym-153349"></a>

## FPlasticSourceControlChangelistState::GetSmallIconName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.cpp, строка 13 · function

```
FName FPlasticSourceControlChangelistState::GetSmallIconName() const
```

Возвращает результат GetIconName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает GetIconName()
```

<a id="sym-153350"></a>

## FPlasticSourceControlChangelistState::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.cpp, строка 18 · function

```
FText FPlasticSourceControlChangelistState::GetDisplayText() const
```

AST · строки 18–21

```
20 Возвращает FText::FromString(Changelist.GetName())
```

<a id="sym-153351"></a>

## FPlasticSourceControlChangelistState::GetDescriptionText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.cpp, строка 23 · function

```
FText FPlasticSourceControlChangelistState::GetDescriptionText() const
```

Возвращает результат FText::FromString с аргументами Description. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FText::FromString(Description)
```

<a id="sym-153352"></a>

## FPlasticSourceControlChangelistState::GetDisplayTooltip

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.cpp, строка 28 · function

```
FText FPlasticSourceControlChangelistState::GetDisplayTooltip() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "Tooltip". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("Tooltip", "Tooltip")
```

<a id="sym-153353"></a>

## FPlasticSourceControlChangelistState::GetTimeStamp

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.cpp, строка 33 · function

```
const FDateTime & FPlasticSourceControlChangelistState::GetTimeStamp() const
```

Границы Ctags · строки 33–36

```
35 Возвращает TimeStamp
```

<a id="sym-153354"></a>

## FPlasticSourceControlChangelistState::GetFilesStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.cpp, строка 38 · function

```
const TArray<FSourceControlStateRef> FPlasticSourceControlChangelistState::GetFilesStates() const
```

AST · строки 38–41

```
40 Возвращает Files
```

<a id="sym-153355"></a>

## FPlasticSourceControlChangelistState::GetFilesStatesNum

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.cpp, строка 43 · function

```
int32 FPlasticSourceControlChangelistState::GetFilesStatesNum() const
```

Возвращает результат Files.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает Files.Num()
```

<a id="sym-153356"></a>

## FPlasticSourceControlChangelistState::GetShelvedFilesStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.cpp, строка 48 · function

```
const TArray<FSourceControlStateRef> FPlasticSourceControlChangelistState::GetShelvedFilesStates() const
```

AST · строки 48–51

```
50 Возвращает ShelvedFiles
```

<a id="sym-153357"></a>

## FPlasticSourceControlChangelistState::GetShelvedFilesStatesNum

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.cpp, строка 53 · function

```
int32 FPlasticSourceControlChangelistState::GetShelvedFilesStatesNum() const
```

Возвращает результат ShelvedFiles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает ShelvedFiles.Num()
```

<a id="sym-153358"></a>

## FPlasticSourceControlChangelistState::GetChangelist

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.cpp, строка 58 · function

```
FSourceControlChangelistRef FPlasticSourceControlChangelistState::GetChangelist() const
```

AST · строки 58–62

```
60 Объявляет — FPlasticSourceControlChangelistRef ChangelistCopy = MakeShareable( new FPlasticSourceControlChangelist(Changelist));
61 Возвращает StaticCastSharedRef<ISourceControlChangelist>(ChangelistCopy)
```

<a id="sym-153359"></a>

## FPlasticSourceControlChangelistState::FPlasticSourceControlChangelistState

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.h, строка 18 · function

```
FPlasticSourceControlChangelistState::FPlasticSourceControlChangelistState(const FPlasticSourceControlChangelist & InChangelist,const FString & InDescription=FString ())
```

AST · строки 18–22

```
19 Инициализирует — : Changelist(InChangelist) , Description(InDescription)
21 Пустое тело функции.
```

<a id="sym-153360"></a>

## FPlasticSourceControlChangelistState::FPlasticSourceControlChangelistState

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.h, строка 24 · function

```
FPlasticSourceControlChangelistState::FPlasticSourceControlChangelistState(FPlasticSourceControlChangelist && InChangelist,FString && InDescription)
```

AST · строки 24–28

```
25 Инициализирует — : Changelist(MoveTemp(InChangelist)) , Description(MoveTemp(InDescription))
27 Пустое тело функции.
```

<a id="sym-153361"></a>

## FPlasticSourceControlChangelistState::GetIconName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.h, строка 34 · prototype

```
FName FPlasticSourceControlChangelistState::GetIconName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153348)

Комментарий исходника

```
Get the name of the icon graphic we should use to display the state in a UI.
@returns the name of the icon to display
```

<a id="sym-153362"></a>

## FPlasticSourceControlChangelistState::GetSmallIconName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.h, строка 40 · prototype

```
FName FPlasticSourceControlChangelistState::GetSmallIconName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153349)

Комментарий исходника

```
Get the name of the small icon graphic we should use to display the state in a UI.
@returns the name of the icon to display
```

<a id="sym-153363"></a>

## FPlasticSourceControlChangelistState::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.h, строка 46 · prototype

```
FText FPlasticSourceControlChangelistState::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153350)

Комментарий исходника

```
Get a text representation of the state
@returns	the text to display for this state
```

<a id="sym-153364"></a>

## FPlasticSourceControlChangelistState::GetDescriptionText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.h, строка 52 · prototype

```
FText FPlasticSourceControlChangelistState::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153351)

Комментарий исходника

```
Get a text representation of the state
@returns	the text to display for this state
```

<a id="sym-153365"></a>

## FPlasticSourceControlChangelistState::GetDisplayTooltip

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.h, строка 58 · prototype

```
FText FPlasticSourceControlChangelistState::GetDisplayTooltip() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153352)

Комментарий исходника

```
Get a tooltip to describe this state
@returns	the text to display for this states tooltip
```

<a id="sym-153366"></a>

## FPlasticSourceControlChangelistState::GetTimeStamp

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.h, строка 64 · prototype

```
const FDateTime & FPlasticSourceControlChangelistState::GetTimeStamp() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153353)

Комментарий исходника

```
Get the timestamp of the last update that was made to this state.
@returns	the timestamp of the last update
```

<a id="sym-153367"></a>

## FPlasticSourceControlChangelistState::GetFilesStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.h, строка 66 · prototype

```
const TArray<FSourceControlStateRef> FPlasticSourceControlChangelistState::GetFilesStates() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153354)

<a id="sym-153368"></a>

## FPlasticSourceControlChangelistState::GetFilesStatesNum

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.h, строка 67 · prototype

```
int32 FPlasticSourceControlChangelistState::GetFilesStatesNum() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153355)

<a id="sym-153369"></a>

## FPlasticSourceControlChangelistState::GetShelvedFilesStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.h, строка 69 · prototype

```
const TArray<FSourceControlStateRef> FPlasticSourceControlChangelistState::GetShelvedFilesStates() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153356)

<a id="sym-153370"></a>

## FPlasticSourceControlChangelistState::GetShelvedFilesStatesNum

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.h, строка 70 · prototype

```
int32 FPlasticSourceControlChangelistState::GetShelvedFilesStatesNum() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153357)

<a id="sym-153371"></a>

## FPlasticSourceControlChangelistState::GetChangelist

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangelistState.h, строка 72 · prototype

```
FSourceControlChangelistRef FPlasticSourceControlChangelistState::GetChangelist() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153358)

<a id="sym-153372"></a>

## FPlasticSourceControlChangeset::PopulateSearchString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangeset.h, строка 20 · function

```
void FPlasticSourceControlChangeset::PopulateSearchString(TArray<FString> & OutStrings) const
```

AST · строки 20–25

```
22 Вызывает OutStrings.Emplace(CreatedBy)
23 Вызывает OutStrings.Emplace(Comment)
24 Вызывает OutStrings.Emplace(Branch)
```

<a id="sym-153373"></a>

## FPlasticSourceControlChangesetsWindow::Register

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangesetsWindow.cpp, строка 16 · function

```
void FPlasticSourceControlChangesetsWindow::Register()
```

AST · строки 16–22

```
18 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(PlasticSourceControlChangesetsWindowTabName, FOnSpawnTab::CreateRaw(this, &FPlasticSourceControlChangesetsWindow::OnSpawnTab)) .SetDisplayName(LOCTEXT("PlasticSourceControlChangesetsWindowTabTitle", "View Changesets")) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.History"))
```

<a id="sym-153374"></a>

## FPlasticSourceControlChangesetsWindow::Unregister

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangesetsWindow.cpp, строка 24 · function

```
void FPlasticSourceControlChangesetsWindow::Unregister()
```

AST · строки 24–27

```
26 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(PlasticSourceControlChangesetsWindowTabName)
```

<a id="sym-153375"></a>

## FPlasticSourceControlChangesetsWindow::OnSpawnTab

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangesetsWindow.cpp, строка 29 · function

```
TSharedRef<SDockTab> FPlasticSourceControlChangesetsWindow::OnSpawnTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 29–36

```
31 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ CreateChangesetsWidget().ToSharedRef() ]
```

<a id="sym-153376"></a>

## FPlasticSourceControlChangesetsWindow::OpenTab

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangesetsWindow.cpp, строка 38 · function

```
void FPlasticSourceControlChangesetsWindow::OpenTab()
```

AST · строки 38–41

```
40 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(PlasticSourceControlChangesetsWindowTabName)
```

<a id="sym-153377"></a>

## FPlasticSourceControlChangesetsWindow::CreateChangesetsWidget

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangesetsWindow.cpp, строка 43 · function

```
TSharedPtr<SWidget> FPlasticSourceControlChangesetsWindow::CreateChangesetsWidget()
```

Возвращает результат SNew с аргументами SPlasticSourceControlChangesetsWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает SNew(SPlasticSourceControlChangesetsWidget)
```

<a id="sym-153378"></a>

## FPlasticSourceControlChangesetsWindow::Register

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangesetsWindow.h, строка 11 · prototype

```
void FPlasticSourceControlChangesetsWindow::Register()
```

[Разбор связанной реализации](symbols-0154.md#sym-153373)

<a id="sym-153379"></a>

## FPlasticSourceControlChangesetsWindow::Unregister

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangesetsWindow.h, строка 12 · prototype

```
void FPlasticSourceControlChangesetsWindow::Unregister()
```

[Разбор связанной реализации](symbols-0154.md#sym-153374)

<a id="sym-153380"></a>

## FPlasticSourceControlChangesetsWindow::OpenTab

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangesetsWindow.h, строка 14 · prototype

```
void FPlasticSourceControlChangesetsWindow::OpenTab()
```

[Разбор связанной реализации](symbols-0154.md#sym-153376)

<a id="sym-153381"></a>

## FPlasticSourceControlChangesetsWindow::OnSpawnTab

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangesetsWindow.h, строка 17 · prototype

```
TSharedRef<class SDockTab> FPlasticSourceControlChangesetsWindow::OnSpawnTab(const class FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0154.md#sym-153375)

<a id="sym-153382"></a>

## FPlasticSourceControlChangesetsWindow::CreateChangesetsWidget

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlChangesetsWindow.h, строка 19 · prototype

```
TSharedPtr<class SWidget> FPlasticSourceControlChangesetsWindow::CreateChangesetsWidget()
```

[Разбор связанной реализации](symbols-0154.md#sym-153377)

<a id="sym-153383"></a>

## FPlasticSourceControlCommand::FPlasticSourceControlCommand

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlCommand.cpp, строка 10 · function

```
FPlasticSourceControlCommand::FPlasticSourceControlCommand(const FSourceControlOperationRef & InOperation,const FPlasticSourceControlWorkerRef & InWorker,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 10–26

```
11 Инициализирует — : Operation(InOperation) , Worker(InWorker) , OperationCompleteDelegate(InOperationCompleteDelegate) , bExecuteProcessed(0) , bCommandSuccessful(false) , bConnectionDropped(false) , bAutoDelete(true) , Concurrency(EConcurrency::Synchronous) , StartTimestamp(FPlatformTime::Seconds())
22 Вызывает check(IsInGameThread())
23 Объявляет — const FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
24 Записывает в PathToWorkspaceRoot значение Provider.GetPathToWorkspaceRoot()
25 Записывает в ChangesetNumber значение Provider.GetChangesetNumber()
```

<a id="sym-153384"></a>

## FPlasticSourceControlCommand::DoWork

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlCommand.cpp, строка 28 · function

```
bool FPlasticSourceControlCommand::DoWork()
```

AST · строки 28–34

```
30 Записывает в bCommandSuccessful значение Worker->Execute(*this)
31 Вызывает FPlatformAtomics::InterlockedExchange(&bExecuteProcessed, 1)
33 Возвращает bCommandSuccessful
```

<a id="sym-153385"></a>

## FPlasticSourceControlCommand::Abandon

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlCommand.cpp, строка 36 · function

```
void FPlasticSourceControlCommand::Abandon()
```

Передаёт управление FPlatformAtomics::InterlockedExchange с аргументами &bExecuteProcessed, 1. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FPlatformAtomics::InterlockedExchange(&bExecuteProcessed, 1)
```

<a id="sym-153386"></a>

## FPlasticSourceControlCommand::DoThreadedWork

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlCommand.cpp, строка 41 · function

```
void FPlasticSourceControlCommand::DoThreadedWork()
```

AST · строки 41–45

```
43 Записывает в Concurrency значение EConcurrency::Asynchronous
44 Вызывает DoWork()
```

<a id="sym-153387"></a>

## FPlasticSourceControlCommand::ReturnResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlCommand.cpp, строка 47 · function

```
ECommandResult::Type FPlasticSourceControlCommand::ReturnResults()
```

AST · строки 47–64

```
50 Перебор — for (FString& String : InfoMessages)
52   Вызывает Operation->AddInfoMessge(FText::FromString(String))
54 Перебор — for (FString& String : ErrorMessages)
56   Вызывает Operation->AddErrorMessge(FText::FromString(String))
60 Объявляет — ECommandResult::Type Result = bCommandSuccessful ? ECommandResult::Succeeded : ECommandResult::Failed;
61 Вызывает OperationCompleteDelegate.ExecuteIfBound(Operation, Result)
63 Возвращает Result
```

<a id="sym-153388"></a>

## FPlasticSourceControlCommand::FPlasticSourceControlCommand

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlCommand.h, строка 18 · prototype

```
FPlasticSourceControlCommand::FPlasticSourceControlCommand(const FSourceControlOperationRef & InOperation,const FPlasticSourceControlWorkerRef & InWorker,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0154.md#sym-153383)

<a id="sym-153389"></a>

## FPlasticSourceControlCommand::DoWork

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlCommand.h, строка 24 · prototype

```
bool FPlasticSourceControlCommand::DoWork()
```

[Разбор связанной реализации](symbols-0154.md#sym-153384)

Комментарий исходника

```
This is where the real thread work is done. All work that is done for
this queued object should be done from within the call to this function.
```

<a id="sym-153390"></a>

## FPlasticSourceControlCommand::Abandon

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlCommand.h, строка 32 · prototype

```
void FPlasticSourceControlCommand::Abandon()
```

[Разбор связанной реализации](symbols-0154.md#sym-153385)

Комментарий исходника

```
Tells the queued work that it is being abandoned so that it can do
per object clean up as needed. This will only be called if it is being
abandoned before completion. NOTE: This requires the object to delete
itself using whatever heap it was allocated in.
```

<a id="sym-153391"></a>

## FPlasticSourceControlCommand::DoThreadedWork

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlCommand.h, строка 38 · prototype

```
void FPlasticSourceControlCommand::DoThreadedWork()
```

[Разбор связанной реализации](symbols-0154.md#sym-153386)

Комментарий исходника

```
This method is also used to tell the object to cleanup but not before
the object has finished it's work.
```

<a id="sym-153392"></a>

## FPlasticSourceControlCommand::ReturnResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlCommand.h, строка 41 · prototype

```
ECommandResult::Type FPlasticSourceControlCommand::ReturnResults()
```

[Разбор связанной реализации](symbols-0154.md#sym-153387)

Комментарий исходника

```
Save any results and call any registered callbacks.
```

<a id="sym-153393"></a>

## FPlasticSourceControlConsole::Register

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlConsole.cpp, строка 9 · function

```
void FPlasticSourceControlConsole::Register()
```

AST с фрагментами · строки 9–20

```
11 Если (!CmConsoleCommand.IsValid())
13   Записывает в CmConsoleCommand значение MakeUnique<FAutoConsoleCommand>( TEXT("cm"), TEXT("Unity Version Control (formerly Plastic SCM) Command Line Interface (cm).\n") TEXT("Run any 'cm' command directly from the Unreal Editor Console.\n") TEXT("Type 'cm showcommands' to get a command list."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FPlasticSourceControlConsole::ExecutePlasticConsoleCommand))
```

<a id="sym-153394"></a>

## FPlasticSourceControlConsole::Unregister

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlConsole.cpp, строка 22 · function

```
void FPlasticSourceControlConsole::Unregister()
```

Передаёт управление CmConsoleCommand.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает CmConsoleCommand.Reset()
```

<a id="sym-153395"></a>

## FPlasticSourceControlConsole::ExecutePlasticConsoleCommand

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlConsole.cpp, строка 27 · function

```
void FPlasticSourceControlConsole::ExecutePlasticConsoleCommand(const TArray<FString> & a_args)
```

AST · строки 27–46

```
30 Если (a_args.Num() < 1)
32   Вызывает ExecutePlasticConsoleCommand(TArray<FString>({TEXT("help")}))
33   Завершает вызов без значения
36 Объявляет — FString Results;
37 Объявляет — FString Errors;
38 Объявляет — const FString Command = a_args[0];
39 Объявляет — TArray<FString> Parameters = a_args;
40 Вызывает Parameters.RemoveAt(0)
41 Вызывает PlasticSourceControlUtils::RunCommand(Command, Parameters, TArray<FString>(), Results, Errors)
42 Если (Results.Len() > 200)
44   Вызывает UE_LOGF(LogSourceControl, Log, "Output:\n%ls", *Results)
```

<a id="sym-153396"></a>

## FPlasticSourceControlConsole::Register

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlConsole.h, строка 17 · prototype

```
void FPlasticSourceControlConsole::Register()
```

[Разбор связанной реализации](symbols-0154.md#sym-153393)

<a id="sym-153397"></a>

## FPlasticSourceControlConsole::Unregister

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlConsole.h, строка 18 · prototype

```
void FPlasticSourceControlConsole::Unregister()
```

[Разбор связанной реализации](symbols-0154.md#sym-153394)

<a id="sym-153398"></a>

## FPlasticSourceControlConsole::ExecutePlasticConsoleCommand

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlConsole.h, строка 22 · prototype

```
void FPlasticSourceControlConsole::ExecutePlasticConsoleCommand(const TArray<FString> & a_args)
```

[Разбор связанной реализации](symbols-0154.md#sym-153395)

Комментарий исходника

```
Unity Version Control Command Line Interface: Run 'cm' commands directly from the Unreal Editor Console.
```

<a id="sym-153399"></a>

## FPlasticSourceControlLock::PopulateSearchString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlLock.h, строка 22 · function

```
void FPlasticSourceControlLock::PopulateSearchString(TArray<FString> & OutStrings) const
```

AST · строки 22–28

```
24 Вызывает OutStrings.Emplace(Path)
25 Вызывает OutStrings.Emplace(Owner)
26 Вызывает OutStrings.Emplace(Branch)
27 Вызывает OutStrings.Emplace(Workspace)
```

<a id="sym-153400"></a>

## FPlasticSourceControlLocksWindow::Register

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlLocksWindow.cpp, строка 15 · function

```
void FPlasticSourceControlLocksWindow::Register()
```

AST · строки 15–21

```
17 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(PlasticSourceControlLocksWindowTabName, FOnSpawnTab::CreateRaw(this, &FPlasticSourceControlLocksWindow::OnSpawnTab)) .SetDisplayName(LOCTEXT("PlasticSourceControlLocksWindowTabTitle", "View Locks")) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Locked"))
```

<a id="sym-153401"></a>

## FPlasticSourceControlLocksWindow::Unregister

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlLocksWindow.cpp, строка 23 · function

```
void FPlasticSourceControlLocksWindow::Unregister()
```

AST · строки 23–26

```
25 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(PlasticSourceControlLocksWindowTabName)
```

<a id="sym-153402"></a>

## FPlasticSourceControlLocksWindow::OnSpawnTab

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlLocksWindow.cpp, строка 28 · function

```
TSharedRef<SDockTab> FPlasticSourceControlLocksWindow::OnSpawnTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 28–35

```
30 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ CreateLocksWidget().ToSharedRef() ]
```

<a id="sym-153403"></a>

## FPlasticSourceControlLocksWindow::OpenTab

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlLocksWindow.cpp, строка 37 · function

```
void FPlasticSourceControlLocksWindow::OpenTab()
```

AST · строки 37–40

```
39 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(PlasticSourceControlLocksWindowTabName)
```

<a id="sym-153404"></a>

## FPlasticSourceControlLocksWindow::CreateLocksWidget

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlLocksWindow.cpp, строка 42 · function

```
TSharedPtr<SWidget> FPlasticSourceControlLocksWindow::CreateLocksWidget()
```

Возвращает результат SNew с аргументами SPlasticSourceControlLocksWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает SNew(SPlasticSourceControlLocksWidget)
```

<a id="sym-153405"></a>

## FPlasticSourceControlLocksWindow::Register

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlLocksWindow.h, строка 11 · prototype

```
void FPlasticSourceControlLocksWindow::Register()
```

[Разбор связанной реализации](symbols-0154.md#sym-153400)

<a id="sym-153406"></a>

## FPlasticSourceControlLocksWindow::Unregister

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlLocksWindow.h, строка 12 · prototype

```
void FPlasticSourceControlLocksWindow::Unregister()
```

[Разбор связанной реализации](symbols-0154.md#sym-153401)

<a id="sym-153407"></a>

## FPlasticSourceControlLocksWindow::OpenTab

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlLocksWindow.h, строка 14 · prototype

```
void FPlasticSourceControlLocksWindow::OpenTab()
```

[Разбор связанной реализации](symbols-0154.md#sym-153403)

<a id="sym-153408"></a>

## FPlasticSourceControlLocksWindow::OnSpawnTab

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlLocksWindow.h, строка 17 · prototype

```
TSharedRef<class SDockTab> FPlasticSourceControlLocksWindow::OnSpawnTab(const class FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0154.md#sym-153402)

<a id="sym-153409"></a>

## FPlasticSourceControlLocksWindow::CreateLocksWidget

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlLocksWindow.h, строка 19 · prototype

```
TSharedPtr<class SWidget> FPlasticSourceControlLocksWindow::CreateLocksWidget()
```

[Разбор связанной реализации](symbols-0154.md#sym-153404)

<a id="sym-153410"></a>

## FPlasticSourceControlMenu::Register

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 39 · function

```
void FPlasticSourceControlMenu::Register()
```

AST · строки 39–51

```
41 Если (bHasRegistered)
43   Завершает вызов без значения
47 Вызывает ExtendRevisionControlMenu()
48 Вызывает ExtendAssetContextMenu()
50 Вызывает ExtendToolbarWithStatusBarWidget()
```

<a id="sym-153411"></a>

## FPlasticSourceControlMenu::Unregister

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 53 · function

```
void FPlasticSourceControlMenu::Unregister()
```

AST · строки 53–68

```
55 Если (!bHasRegistered)
57   Завершает вызов без значения
61 Если (UToolMenus* ToolMenus = UToolMenus::TryGet())
63   Вызывает ToolMenus->UnregisterOwnerByName(UnityVersionControlMainMenuOwnerName)
64   Вызывает ToolMenus->UnregisterOwnerByName(UnityVersionControlAssetContextLocksMenuOwnerName)
65   Вызывает ToolMenus->UnregisterOwnerByName(UnityVersionControlStatusBarMenuOwnerName)
66   Записывает в bHasRegistered значение false
```

<a id="sym-153412"></a>

## FPlasticSourceControlMenu::ExtendToolbarWithStatusBarWidget

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 70 · function

```
void FPlasticSourceControlMenu::ExtendToolbarWithStatusBarWidget()
```

AST · строки 70–80

```
72 Объявляет — const FToolMenuOwnerScoped SourceControlMenuOwner(UnityVersionControlStatusBarMenuOwnerName);
74 Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.StatusBar.ToolBar");
75 Объявляет — FToolMenuSection& Section = ToolbarMenu->AddSection("Unity Version Control", FText::GetEmpty(), FToolMenuInsert("SourceControl", EToolMenuInsertType::Before));
77 Вызывает Section.AddEntry( FToolMenuEntry::InitWidget("UnityVersionControlStatusBar", SNew(SPlasticSourceControlStatusBar), FText::GetEmpty(), true, false) )
```

<a id="sym-153413"></a>

## FPlasticSourceControlMenu::ExtendRevisionControlMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 82 · function

```
void FPlasticSourceControlMenu::ExtendRevisionControlMenu()
```

AST · строки 82–104

```
84 Объявляет — const FToolMenuOwnerScoped SourceControlMenuOwner(UnityVersionControlMainMenuOwnerName);
86 Если (UToolMenu* SourceControlMenu = UToolMenus::Get()->ExtendMenu("StatusBar.ToolBar.SourceControl"))
88   Объявляет — FToolMenuSection& Section = SourceControlMenu->AddSection("PlasticSourceControlActions", LOCTEXT("PlasticSourceControlMenuHeadingActions", "Unity Version Control"), FToolMenuInsert(NAME_None, EToolMenuInsertType::First));
90   Вызывает AddMenuExtension(Section)
92   Записывает в bHasRegistered значение true
95 Если (UToolMenu* ToolsMenu = UToolMenus::Get()->ExtendMenu("MainFrame.MainMenu.Tools"))
97   Если (FToolMenuSection* Section = ToolsMenu->FindSection("Source Control"))
99     Вызывает AddViewBranches(*Section)
100     Вызывает AddViewChangesets(*Section)
101     Вызывает AddViewLocks(*Section)
```

<a id="sym-153414"></a>

## FPlasticSourceControlMenu::ExtendAssetContextMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 106 · function

```
void FPlasticSourceControlMenu::ExtendAssetContextMenu()
```

AST · строки 106–132

```
108 Объявляет — const FToolMenuOwnerScoped SourceControlMenuOwner(UnityVersionControlAssetContextLocksMenuOwnerName);
109 Если (UToolMenu* const Menu = UToolMenus::Get()->ExtendMenu(TEXT("ContentBrowser.AssetContextMenu")))
111   Объявляет — FToolMenuSection& Section = Menu->AddSection(TEXT("PlasticAssetContextLocksMenuSection"), FText::GetEmpty(), FToolMenuInsert("AssetContextReferences", EToolMenuInsertType::After));
112   Вызывает Section.AddDynamicEntry(TEXT("PlasticActions"), FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>(); if (!Context || !Context->bCanBeModified || Context->SelectedAssets.Num() == 0 || !ensure(FPlasticSourceControlModule::IsLoaded())) { return; } TArray<FAssetData> AssetObjectPaths = Context->SelectedAssets; InSection.AddSubMenu( TEXT("PlasticActionsSubMenu"), LOCTEXT("Plastic_ContextMenu", "Revision Control Locks"), FText::GetEmpty(), FNewMenuDelegate::CreateRaw(this, &FPlasticSourceControlMenu::GeneratePlasticAssetContextMenu, MoveTemp(AssetObjectPaths)), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "PropertyWindow.Locked") ); }))
```

<a id="sym-153415"></a>

## FPlasticSourceControlMenu::ExtendAssetContextMenu::__anonb7ef2d9f0102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 113 · function

```
FPlasticSourceControlMenu::ExtendAssetContextMenu::__anonb7ef2d9f0102(FToolMenuSection& InSection)
```

Лямбда AST · строки 113–130

```
112 Захват лямбды — [this]
114 Объявляет — UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
116 Если (!Context || !Context->bCanBeModified || Context->SelectedAssets.Num() == 0 || !ensure(FPlasticSourceControlModule::IsLoaded()))
118   Завершает вызов без значения
120 Объявляет — TArray<FAssetData> AssetObjectPaths = Context->SelectedAssets;
122 Вызывает InSection.AddSubMenu( TEXT("PlasticActionsSubMenu"), LOCTEXT("Plastic_ContextMenu", "Revision Control Locks"), FText::GetEmpty(), FNewMenuDelegate::CreateRaw(this, &FPlasticSourceControlMenu::GeneratePlasticAssetContextMenu, MoveTemp(AssetObjectPaths)), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "PropertyWindow.Locked") )
```

<a id="sym-153416"></a>

## FPlasticSourceControlMenu::GeneratePlasticAssetContextMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 134 · function

```
void FPlasticSourceControlMenu::GeneratePlasticAssetContextMenu(FMenuBuilder & MenuBuilder,TArray<FAssetData> InAssetObjectPaths)
```

AST · строки 134–181

```
136 Объявляет — const FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
137 Объявляет — const TArray<FString> Files = PackageUtils::AssetDataToFileNames(InAssetObjectPaths);
138 Объявляет — const TArray<FPlasticSourceControlLockRef> SelectedLocks = PlasticSourceControlUtils::GetLocksForWorkingBranch(Provider, Files);
140 Вызывает MenuBuilder.BeginSection("AssetPlasticActions", LOCTEXT("UnityVersionControlAssetContextLocksMenuHeading", "Unity Version Control Locks"))
143 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PlasticReleaseLock", "Release Lock"), LOCTEXT("PlasticReleaseLockTooltip", "Release Lock(s) on the selected assets.\nReleasing locks will allow other users to keep working on these files and retrieve locks (on the same branch, in the latest revision)."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PropertyWindow.Unlocked"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::ExecuteReleaseLocks, SelectedLocks), FCanExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::CanReleaseLocks, SelectedLocks) ) )
155 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PlasticRemoveLock", "Remove Lock"), LOCTEXT("PlasticRemoveLockTooltip", "Remove Lock(s) on the selected assets.\nRemoving locks will allow other users to edit these files anywhere (on any branch) increasing the risk of future merge conflicts."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PropertyWindow.Unlocked"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::ExecuteRemoveLocks, SelectedLocks), FCanExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::CanRemoveLocks, SelectedLocks) ) )
166 Объявляет — FString OrganizationName = FPlasticSourceControlModule::Get().GetProvider().GetCloudOrganization();
167 Если (!OrganizationName.IsEmpty())
169   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PlasticLockRulesURL", "Configure Lock Rules"), LOCTEXT("PlasticLockRulesURLTooltip", "Navigate to lock rules configuration page in the Unity Dashboard."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PropertyWindow.Locked"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::VisitLockRulesURLClicked, MoveTemp(OrganizationName)), FCanExecuteAction() ) )
180 Вызывает MenuBuilder.EndSection()
```

<a id="sym-153417"></a>

## FPlasticSourceControlMenu::CanReleaseLocks

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 183 · function

```
bool FPlasticSourceControlMenu::CanReleaseLocks(TArray<FPlasticSourceControlLockRef> InSelectedLocks) const
```

AST · строки 183–195

```
185 Перебор — for (const FPlasticSourceControlLockRef& Lock : InSelectedLocks)
188   Если (Lock->bIsLocked)
190     Возвращает true
194 Возвращает false
```

<a id="sym-153418"></a>

## FPlasticSourceControlMenu::CanRemoveLocks

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 197 · function

```
bool FPlasticSourceControlMenu::CanRemoveLocks(TArray<FPlasticSourceControlLockRef> InSelectedLocks) const
```

AST · строки 197–201

```
200 Возвращает (InSelectedLocks.Num() > 0)
```

<a id="sym-153419"></a>

## FPlasticSourceControlMenu::ExecuteReleaseLocks

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 203 · function

```
void FPlasticSourceControlMenu::ExecuteReleaseLocks(TArray<FPlasticSourceControlLockRef> InSelectedLocks)
```

AST · строки 203–206

```
205 Вызывает ExecuteUnlock(MoveTemp(InSelectedLocks), false)
```

<a id="sym-153420"></a>

## FPlasticSourceControlMenu::ExecuteRemoveLocks

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 208 · function

```
void FPlasticSourceControlMenu::ExecuteRemoveLocks(TArray<FPlasticSourceControlLockRef> InSelectedLocks)
```

AST · строки 208–211

```
210 Вызывает ExecuteUnlock(MoveTemp(InSelectedLocks), true)
```

<a id="sym-153421"></a>

## FPlasticSourceControlMenu::ExecuteUnlock

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 213 · function

```
void FPlasticSourceControlMenu::ExecuteUnlock(TArray<FPlasticSourceControlLockRef> && InSelectedLocks,const bool bInRemove)
```

AST · строки 213–242

```
215 Если (!Notification.IsInProgress())
218   Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
219   Объявляет — const FString& WorkspaceRoot = Provider.GetPathToWorkspaceRoot();
220   Объявляет — const TArray<FString> Files = PlasticSourceControlUtils::LocksToFileNames(WorkspaceRoot, InSelectedLocks);
221   Объявляет — TSharedRef<FPlasticUnlock, ESPMode::ThreadSafe> UnlockOperation = ISourceControlOperation::Create<FPlasticUnlock>();
222   Записывает в UnlockOperation->bRemove значение bInRemove
223   Записывает в UnlockOperation->Locks значение MoveTemp(InSelectedLocks)
224   Объявляет — const ECommandResult::Type Result = Provider.Execute(UnlockOperation, Files, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateRaw(this, &FPlasticSourceControlMenu::OnSourceControlOperationComplete));
225   Если (Result == ECommandResult::Succeeded)
228     Вызывает Notification.DisplayInProgress(UnlockOperation->GetInProgressString())
230   Иначе
233     Вызывает FNotification::DisplayFailure(UnlockOperation.Get())
236 Иначе
238   Объявляет — FMessageLog SourceControlLog("SourceControl");
239   Вызывает SourceControlLog.Warning(LOCTEXT("SourceControlMenu_InProgress", "Source control operation already in progress"))
240   Вызывает SourceControlLog.Notify()
```

<a id="sym-153422"></a>

## FPlasticSourceControlMenu::IsSourceControlConnected

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 244 · function

```
bool FPlasticSourceControlMenu::IsSourceControlConnected() const
```

AST · строки 244–248

```
246 Объявляет — const ISourceControlProvider& Provider = ISourceControlModule::Get().GetProvider();
247 Возвращает Provider.IsEnabled() && Provider.IsAvailable()
```

<a id="sym-153423"></a>

## FPlasticSourceControlMenu::SyncProjectClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 250 · function

```
void FPlasticSourceControlMenu::SyncProjectClicked()
```

AST · строки 250–281

```
252 Если (!Notification.IsInProgress())
255   Вызывает PackageUtils::SaveDirtyPackages()
258   Вызывает PackageUtils::UnlinkPackages(PackageUtils::ListAllPackages())
261   Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
262   Объявляет — TSharedRef<FPlasticSyncAll, ESPMode::ThreadSafe> SyncOperation = ISourceControlOperation::Create<FPlasticSyncAll>();
263   Объявляет — const ECommandResult::Type Result = Provider.Execute(SyncOperation, TArray<FString>(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateRaw(this, &FPlasticSourceControlMenu::OnSyncAllOperationComplete));
264   Если (Result == ECommandResult::Succeeded)
267     Вызывает Notification.DisplayInProgress(SyncOperation->GetInProgressString())
269   Иначе
272     Вызывает FNotification::DisplayFailure(SyncOperation.Get())
275 Иначе
277   Объявляет — FMessageLog SourceControlLog("SourceControl");
278   Вызывает SourceControlLog.Warning(LOCTEXT("SourceControlMenu_InProgress", "Source control operation already in progress"))
279   Вызывает SourceControlLog.Notify()
```

<a id="sym-153424"></a>

## FPlasticSourceControlMenu::RevertUnchangedClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 283 · function

```
void FPlasticSourceControlMenu::RevertUnchangedClicked()
```

AST · строки 283–308

```
285 Если (!Notification.IsInProgress())
288   Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
289   Объявляет — TSharedRef<FPlasticRevertUnchanged, ESPMode::ThreadSafe> RevertUnchangedOperation = ISourceControlOperation::Create<FPlasticRevertUnchanged>();
290   Объявляет — const ECommandResult::Type Result = Provider.Execute(RevertUnchangedOperation, TArray<FString>(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateRaw(this, &FPlasticSourceControlMenu::OnSourceControlOperationComplete));
291   Если (Result == ECommandResult::Succeeded)
294     Вызывает Notification.DisplayInProgress(RevertUnchangedOperation->GetInProgressString())
296   Иначе
299     Вызывает FNotification::DisplayFailure(RevertUnchangedOperation.Get())
302 Иначе
304   Объявляет — FMessageLog SourceControlLog("SourceControl");
305   Вызывает SourceControlLog.Warning(LOCTEXT("SourceControlMenu_InProgress", "Source control operation already in progress"))
306   Вызывает SourceControlLog.Notify()
```

<a id="sym-153425"></a>

## FPlasticSourceControlMenu::RevertAllClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 310 · function

```
void FPlasticSourceControlMenu::RevertAllClicked()
```

AST · строки 310–352

```
312 Если (!Notification.IsInProgress())
315   Объявляет — const FText AskRevertAllWarning(LOCTEXT("SourceControlMenu_AskRevertAll", "Revert all modifications into the workspace?\n" "This cannot be undone."));
317   Объявляет — const EAppReturnType::Type Choice = FMessageDialog::Open( EAppMsgCategory::Warning, EAppMsgType::OkCancel, AskRevertAllWarning , LOCTEXT("SourceControlMenu_AskRevertAllTitle", "Revert All?") );
322   Если (Choice == EAppReturnType::Ok)
325     Вызывает PackageUtils::SaveDirtyPackages()
328     Вызывает PackageUtils::UnlinkPackages(PackageUtils::ListAllPackages())
331     Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
332     Объявляет — TSharedRef<FPlasticRevertAll, ESPMode::ThreadSafe> RevertAllOperation = ISourceControlOperation::Create<FPlasticRevertAll>();
333     Объявляет — const ECommandResult::Type Result = Provider.Execute(RevertAllOperation, TArray<FString>(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateRaw(this, &FPlasticSourceControlMenu::OnRevertAllOperationComplete));
334     Если (Result == ECommandResult::Succeeded)
337       Вызывает Notification.DisplayInProgress(RevertAllOperation->GetInProgressString())
339     Иначе
342       Вызывает FNotification::DisplayFailure(RevertAllOperation.Get())
346 Иначе
348   Объявляет — FMessageLog SourceControlLog("SourceControl");
349   Вызывает SourceControlLog.Warning(LOCTEXT("SourceControlMenu_InProgress", "Source control operation already in progress"))
350   Вызывает SourceControlLog.Notify()
```

<a id="sym-153426"></a>

## FPlasticSourceControlMenu::SwitchToPartialWorkspaceClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 354 · function

```
void FPlasticSourceControlMenu::SwitchToPartialWorkspaceClicked()
```

AST · строки 354–390

```
356 Если (!Notification.IsInProgress())
359   Объявляет — const FText SwitchToPartialQuestion(LOCTEXT("SourceControlMenu_AskSwitchToPartialWorkspace", "Switch to Gluon partial workspace?\n" "Please note that in order to switch back to a regular workspace you will need to undo any local changes."));
361   Объявляет — const EAppReturnType::Type Choice = FMessageDialog::Open( EAppMsgCategory::Info, EAppMsgType::OkCancel, SwitchToPartialQuestion , LOCTEXT("SourceControlMenu_SwitchToPartialTitle", "Switch to Gluon partial workspace?") );
366   Если (Choice == EAppReturnType::Ok)
369     Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
370     Объявляет — TSharedRef<FPlasticSwitchToPartialWorkspace, ESPMode::ThreadSafe> SwitchOperation = ISourceControlOperation::Create<FPlasticSwitchToPartialWorkspace>();
371     Объявляет — const ECommandResult::Type Result = Provider.Execute(SwitchOperation, TArray<FString>(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateRaw(this, &FPlasticSourceControlMenu::OnSourceControlOperationComplete));
372     Если (Result == ECommandResult::Succeeded)
375       Вызывает Notification.DisplayInProgress(SwitchOperation->GetInProgressString())
377     Иначе
380       Вызывает FNotification::DisplayFailure(SwitchOperation.Get())
384 Иначе
386   Объявляет — FMessageLog SourceControlLog("SourceControl");
387   Вызывает SourceControlLog.Warning(LOCTEXT("SourceControlMenu_InProgress", "Source control operation already in progress"))
388   Вызывает SourceControlLog.Notify()
```

<a id="sym-153427"></a>

## FPlasticSourceControlMenu::CanSwitchToPartialWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 392 · function

```
bool FPlasticSourceControlMenu::CanSwitchToPartialWorkspace() const
```

AST · строки 392–395

```
394 Возвращает !FPlasticSourceControlModule::Get().GetProvider().IsPartialWorkspace()
```

<a id="sym-153428"></a>

## FPlasticSourceControlMenu::ShowSourceControlEditorPreferences

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 397 · function

```
void FPlasticSourceControlMenu::ShowSourceControlEditorPreferences() const
```

AST · строки 397–403

```
399 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
401   Вызывает SettingsModule->ShowViewer("Editor", "General", "LoadingSaving")
```

<a id="sym-153429"></a>

## FPlasticSourceControlMenu::ShowSourceControlProjectSettings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 405 · function

```
void FPlasticSourceControlMenu::ShowSourceControlProjectSettings() const
```

AST · строки 405–411

```
407 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
409   Вызывает SettingsModule->ShowViewer("Project", "Editor", "SourceControlPreferences")
```

<a id="sym-153430"></a>

## FPlasticSourceControlMenu::ShowSourceControlPlasticScmProjectSettings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 413 · function

```
void FPlasticSourceControlMenu::ShowSourceControlPlasticScmProjectSettings() const
```

AST · строки 413–419

```
415 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
417   Вызывает SettingsModule->ShowViewer("Project", "Editor", "PlasticSourceControlProjectSettings")
```

<a id="sym-153431"></a>

## FPlasticSourceControlMenu::VisitDocsURLClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 421 · function

```
void FPlasticSourceControlMenu::VisitDocsURLClicked() const
```

AST · строки 421–429

```
424 Объявляет — const TSharedPtr<IPlugin> Plugin = FPlasticSourceControlModule::GetPlugin();
425 Если (Plugin.IsValid())
427   Вызывает FPlatformProcess::LaunchURL(*Plugin->GetDescriptor().DocsURL, NULL, NULL)
```

<a id="sym-153432"></a>

## FPlasticSourceControlMenu::VisitSupportURLClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 431 · function

```
void FPlasticSourceControlMenu::VisitSupportURLClicked() const
```

AST · строки 431–439

```
434 Объявляет — const TSharedPtr<IPlugin> Plugin = FPlasticSourceControlModule::GetPlugin();
435 Если (Plugin.IsValid())
437   Вызывает FPlatformProcess::LaunchURL(*Plugin->GetDescriptor().SupportURL, NULL, NULL)
```

<a id="sym-153433"></a>

## FPlasticSourceControlMenu::VisitLockRulesURLClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 441 · function

```
void FPlasticSourceControlMenu::VisitLockRulesURLClicked(const FString InOrganizationName) const
```

Передаёт управление PlasticSourceControlUtils::OpenLockRulesInCloudDashboard с аргументами InOrganizationName. Сам вызов записан как отдельная инструкция.

AST · строки 441–444

```
443 Вызывает PlasticSourceControlUtils::OpenLockRulesInCloudDashboard(InOrganizationName)
```

<a id="sym-153434"></a>

## FPlasticSourceControlMenu::OpenDesktopApplication

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 446 · function

```
void FPlasticSourceControlMenu::OpenDesktopApplication() const
```

Передаёт управление PlasticSourceControlUtils::OpenDesktopApplication без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 446–449

```
448 Вызывает PlasticSourceControlUtils::OpenDesktopApplication()
```

<a id="sym-153435"></a>

## FPlasticSourceControlMenu::OpenBranchesWindow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 451 · function

```
void FPlasticSourceControlMenu::OpenBranchesWindow() const
```

AST · строки 451–454

```
453 Вызывает FPlasticSourceControlModule::Get().GetBranchesWindow().OpenTab()
```

<a id="sym-153436"></a>

## FPlasticSourceControlMenu::OpenChangesetsWindow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 456 · function

```
void FPlasticSourceControlMenu::OpenChangesetsWindow() const
```

AST · строки 456–459

```
458 Вызывает FPlasticSourceControlModule::Get().GetChangesetsWindow().OpenTab()
```

<a id="sym-153437"></a>

## FPlasticSourceControlMenu::OpenLocksWindow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 461 · function

```
void FPlasticSourceControlMenu::OpenLocksWindow() const
```

AST · строки 461–464

```
463 Вызывает FPlasticSourceControlModule::Get().GetLocksWindow().OpenTab()
```

<a id="sym-153438"></a>

## FPlasticSourceControlMenu::OnSyncAllOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 466 · function

```
void FPlasticSourceControlMenu::OnSyncAllOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 466–473

```
468 Вызывает OnSourceControlOperationComplete(InOperation, InResult)
471 Объявляет — TSharedRef<FPlasticSyncAll, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPlasticSyncAll>(InOperation);
472 Вызывает PackageUtils::ReloadPackages(Operation->UpdatedFiles)
```

<a id="sym-153439"></a>

## FPlasticSourceControlMenu::OnRevertAllOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 475 · function

```
void FPlasticSourceControlMenu::OnRevertAllOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 475–482

```
477 Вызывает OnSourceControlOperationComplete(InOperation, InResult)
480 Объявляет — TSharedRef<FPlasticRevertAll, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPlasticRevertAll>(InOperation);
481 Вызывает PackageUtils::ReloadPackages(Operation->UpdatedFiles)
```

<a id="sym-153440"></a>

## FPlasticSourceControlMenu::OnSourceControlOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 484 · function

```
void FPlasticSourceControlMenu::OnSourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 484–489

```
486 Вызывает Notification.RemoveInProgress()
488 Вызывает FNotification::DisplayResult(InOperation, InResult)
```

<a id="sym-153441"></a>

## FPlasticSourceControlMenu::AddMenuExtension

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 492 · function

```
void FPlasticSourceControlMenu::AddMenuExtension(FToolMenuSection & Menu)
```

AST · строки 492–628

```
494 Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
496 Вызывает Menu.AddMenuEntry( "PlasticSync", LOCTEXT("PlasticSync", "Sync/Update Workspace"), LOCTEXT("PlasticSyncTooltip", "Update the workspace to the latest changeset of the branch, and reload all affected assets."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.Actions.Sync"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::SyncProjectClicked), FCanExecuteAction() ) )
507 Вызывает Menu.AddMenuEntry( "PlasticRevertUnchanged", LOCTEXT("PlasticRevertUnchanged", "Revert Unchanged"), LOCTEXT("PlasticRevertUnchangedTooltip", "Revert checked-out but unchanged files in the workspace."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.Actions.Revert"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::RevertUnchangedClicked), FCanExecuteAction() ) )
518 Вызывает Menu.AddMenuEntry( "PlasticRevertAll", LOCTEXT("PlasticRevertAll", "Revert All"), LOCTEXT("PlasticRevertAllTooltip", "Revert all files in the workspace to their controlled/unchanged state."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.Actions.Revert"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::RevertAllClicked), FCanExecuteAction() ) )
529 Вызывает Menu.AddMenuEntry( "SwitchToPartialWorkspace", LOCTEXT("SwitchToPartialWorkspace", "Switch to Gluon Partial Workspace"), LOCTEXT("SwitchToPartialWorkspaceTooltip", "Update the workspace to a Gluon partial mode for a simplified workflow.\n" "Allows to update and check in files individually as opposed to the whole workspace.\nIt doesn't work with branches or shelves."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Cut"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::SwitchToPartialWorkspaceClicked), FCanExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::CanSwitchToPartialWorkspace) ) )
541 Вызывает Menu.AddMenuEntry( "SourceControlEditorPreferences", LOCTEXT("SourceControlEditorPreferences", "Editor Preferences - Source Control"), LOCTEXT("SourceControlEditorPreferencesTooltip", "Open the Load & Save section with Source Control in the Editor Preferences."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorPreferences.TabIcon"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::ShowSourceControlEditorPreferences), FCanExecuteAction() ) )
552 Вызывает Menu.AddMenuEntry( "SourceControlProjectSettings", LOCTEXT("SourceControlProjectSettings", "Project Settings - Revision Control"), LOCTEXT("SourceControlProjectSettingsTooltip", "Open the Revision Control section in the Project Settings."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ProjectSettings.TabIcon"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::ShowSourceControlProjectSettings), FCanExecuteAction() ) )
563 Вызывает Menu.AddMenuEntry( "PlasticProjectSettings", LOCTEXT("PlasticProjectSettings", "Project Settings - Source Control - Unity Version Control"), LOCTEXT("PlasticProjectSettingsTooltip", "Open the Unity Version Control (formerly Plastic SCM) section in the Project Settings."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ProjectSettings.TabIcon"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::ShowSourceControlPlasticScmProjectSettings), FCanExecuteAction() ) )
574 Вызывает Menu.AddMenuEntry( "PlasticDocsURL", LOCTEXT("PlasticDocsURL", "Plugin's Documentation"), LOCTEXT("PlasticDocsURLTooltip", "Visit documentation of the plugin on Github."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Documentation"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::VisitDocsURLClicked), FCanExecuteAction() ) )
585 Вызывает Menu.AddMenuEntry( "PlasticSupportURL", LOCTEXT("PlasticSupportURL", "Unity Version Control Support"), LOCTEXT("PlasticSupportURLTooltip", "Submit a support request for Unity Version Control (formerly Plastic SCM)."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Support"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::VisitSupportURLClicked), FCanExecuteAction() ) )
596 Объявляет — FString OrganizationName = FPlasticSourceControlModule::Get().GetProvider().GetCloudOrganization();
597 Если (!OrganizationName.IsEmpty())
599   Вызывает Menu.AddMenuEntry( "PlasticLockRulesURL", LOCTEXT("PlasticLockRulesURL", "Configure Lock Rules"), LOCTEXT("PlasticLockRulesURLTooltip", "Navigate to lock rules configuration page in the Unity Dashboard."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PropertyWindow.Locked"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::VisitLockRulesURLClicked, MoveTemp(OrganizationName)), FCanExecuteAction() ) )
611 Вызывает Menu.AddMenuEntry( "PlasticDesktopApp", TAttribute<FText>::CreateLambda([&Provider]() { return Provider.IsPartialWorkspace() ? LOCTEXT("PlasticGluon", "Open in Gluon") : LOCTEXT("PlasticDesktopApp", "Open in Desktop App"); }), TAttribute<FText>::CreateLambda([&Provider]() { return Provider.IsPartialWorkspace() ? LOCTEXT("PlasticDesktopAppTooltip", "Open the workspace in Unity Version Control Gluon Application.") : LOCTEXT("PlasticGluonTooltip", "Open the workspace in Unity Version Control Desktop Application."); }), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.UserDefinedStruct"), FUIAction(FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::OpenDesktopApplication)) )
625 Вызывает AddViewBranches(Menu)
626 Вызывает AddViewChangesets(Menu)
627 Вызывает AddViewLocks(Menu)
```

<a id="sym-153442"></a>

## FPlasticSourceControlMenu::AddMenuExtension::__anonb7ef2d9f0202

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 614 · function

```
FPlasticSourceControlMenu::AddMenuExtension::__anonb7ef2d9f0202()
```

Лямбда AST · строки 614–616

```
613 Захват лямбды — [&Provider]
615 Возвращает Provider.IsPartialWorkspace() ? LOCTEXT("PlasticGluon", "Open in Gluon") : LOCTEXT("PlasticDesktopApp", "Open in Desktop App")
```

<a id="sym-153443"></a>

## FPlasticSourceControlMenu::AddMenuExtension::__anonb7ef2d9f0302

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 618 · function

```
FPlasticSourceControlMenu::AddMenuExtension::__anonb7ef2d9f0302()
```

Лямбда AST · строки 618–620

```
617 Захват лямбды — [&Provider]
619 Возвращает Provider.IsPartialWorkspace() ? LOCTEXT("PlasticDesktopAppTooltip", "Open the workspace in Unity Version Control Gluon Application.") : LOCTEXT("PlasticGluonTooltip", "Open the workspace in Unity Version Control Desktop Application.")
```

<a id="sym-153444"></a>

## FPlasticSourceControlMenu::AddViewBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 630 · function

```
void FPlasticSourceControlMenu::AddViewBranches(FToolMenuSection & Menu)
```

AST · строки 630–642

```
632 Вызывает Menu.AddMenuEntry( TEXT("PlasticBranchesWindow"), LOCTEXT("PlasticBranchesWindow", "View Branches"), LOCTEXT("PlasticBranchesWindowTooltip", "Open the Branches window."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.Branch"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::OpenBranchesWindow), FCanExecuteAction() ) )
```

<a id="sym-153445"></a>

## FPlasticSourceControlMenu::AddViewChangesets

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 644 · function

```
void FPlasticSourceControlMenu::AddViewChangesets(FToolMenuSection & Menu)
```

AST · строки 644–656

```
646 Вызывает Menu.AddMenuEntry( TEXT("PlasticChangesetsWindow"), LOCTEXT("PlasticChangesetsWindow", "View Changesets"), LOCTEXT("PlasticChangesetsWindowTooltip", "Open the Changesets window."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.Actions.History"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::OpenChangesetsWindow), FCanExecuteAction() ) )
```

<a id="sym-153446"></a>

## FPlasticSourceControlMenu::AddViewLocks

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 658 · function

```
void FPlasticSourceControlMenu::AddViewLocks(FToolMenuSection & Menu)
```

AST · строки 658–672

```
660 Объявляет — const bool bVersionSupportsSmartLocks = FPlasticSourceControlModule::Get().GetProvider().GetPlasticScmVersion() >= PlasticSourceControlVersions::SmartLocks;
662 Вызывает Menu.AddMenuEntry( TEXT("PlasticLocksWindow"), LOCTEXT("PlasticLocksWindow", "View Locks"), LOCTEXT("PlasticLocksWindowTooltip", "Open the Locks window."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PropertyWindow.Locked"), FUIAction( FExecuteAction::CreateRaw(this, &FPlasticSourceControlMenu::OpenLocksWindow), FCanExecuteAction::CreateLambda([bVersionSupportsSmartLocks]() { return bVersionSupportsSmartLocks; }) ) )
```

<a id="sym-153447"></a>

## FPlasticSourceControlMenu::AddViewLocks::__anonb7ef2d9f0402

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.cpp, строка 669 · function

```
FPlasticSourceControlMenu::AddViewLocks::__anonb7ef2d9f0402()
```

Лямбда AST · строки 669–669

```
669 Захват лямбды — [bVersionSupportsSmartLocks]
669 Возвращает bVersionSupportsSmartLocks
```

<a id="sym-153448"></a>

## FPlasticSourceControlMenu::Register

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 19 · prototype

```
void FPlasticSourceControlMenu::Register()
```

[Разбор связанной реализации](symbols-0154.md#sym-153410)

<a id="sym-153449"></a>

## FPlasticSourceControlMenu::Unregister

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 20 · prototype

```
void FPlasticSourceControlMenu::Unregister()
```

[Разбор связанной реализации](symbols-0154.md#sym-153411)

<a id="sym-153450"></a>

## FPlasticSourceControlMenu::SyncProjectClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 23 · prototype

```
void FPlasticSourceControlMenu::SyncProjectClicked()
```

[Разбор связанной реализации](symbols-0154.md#sym-153423)

Комментарий исходника

```
This functions will be bound to appropriate Command.
```

<a id="sym-153451"></a>

## FPlasticSourceControlMenu::RevertUnchangedClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 24 · prototype

```
void FPlasticSourceControlMenu::RevertUnchangedClicked()
```

[Разбор связанной реализации](symbols-0154.md#sym-153424)

<a id="sym-153452"></a>

## FPlasticSourceControlMenu::RevertAllClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 25 · prototype

```
void FPlasticSourceControlMenu::RevertAllClicked()
```

[Разбор связанной реализации](symbols-0154.md#sym-153425)

<a id="sym-153453"></a>

## FPlasticSourceControlMenu::SwitchToPartialWorkspaceClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 26 · prototype

```
void FPlasticSourceControlMenu::SwitchToPartialWorkspaceClicked()
```

[Разбор связанной реализации](symbols-0154.md#sym-153426)

<a id="sym-153454"></a>

## FPlasticSourceControlMenu::CanSwitchToPartialWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 27 · prototype

```
bool FPlasticSourceControlMenu::CanSwitchToPartialWorkspace() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153427)

<a id="sym-153455"></a>

## FPlasticSourceControlMenu::ShowSourceControlEditorPreferences

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 28 · prototype

```
void FPlasticSourceControlMenu::ShowSourceControlEditorPreferences() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153428)

<a id="sym-153456"></a>

## FPlasticSourceControlMenu::ShowSourceControlProjectSettings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 29 · prototype

```
void FPlasticSourceControlMenu::ShowSourceControlProjectSettings() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153429)

<a id="sym-153457"></a>

## FPlasticSourceControlMenu::ShowSourceControlPlasticScmProjectSettings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 30 · prototype

```
void FPlasticSourceControlMenu::ShowSourceControlPlasticScmProjectSettings() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153430)

<a id="sym-153458"></a>

## FPlasticSourceControlMenu::VisitDocsURLClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 31 · prototype

```
void FPlasticSourceControlMenu::VisitDocsURLClicked() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153431)

<a id="sym-153459"></a>

## FPlasticSourceControlMenu::VisitSupportURLClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 32 · prototype

```
void FPlasticSourceControlMenu::VisitSupportURLClicked() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153432)

<a id="sym-153460"></a>

## FPlasticSourceControlMenu::VisitLockRulesURLClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 33 · prototype

```
void FPlasticSourceControlMenu::VisitLockRulesURLClicked(const FString InOrganizationName) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153433)

<a id="sym-153461"></a>

## FPlasticSourceControlMenu::OpenDesktopApplication

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 34 · prototype

```
void FPlasticSourceControlMenu::OpenDesktopApplication() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153434)

<a id="sym-153462"></a>

## FPlasticSourceControlMenu::OpenBranchesWindow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 35 · prototype

```
void FPlasticSourceControlMenu::OpenBranchesWindow() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153435)

<a id="sym-153463"></a>

## FPlasticSourceControlMenu::OpenChangesetsWindow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 36 · prototype

```
void FPlasticSourceControlMenu::OpenChangesetsWindow() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153436)

<a id="sym-153464"></a>

## FPlasticSourceControlMenu::OpenLocksWindow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 37 · prototype

```
void FPlasticSourceControlMenu::OpenLocksWindow() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153437)

<a id="sym-153465"></a>

## FPlasticSourceControlMenu::IsSourceControlConnected

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 40 · prototype

```
bool FPlasticSourceControlMenu::IsSourceControlConnected() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153422)

<a id="sym-153466"></a>

## FPlasticSourceControlMenu::AddMenuExtension

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 42 · prototype

```
void FPlasticSourceControlMenu::AddMenuExtension(FToolMenuSection & Menu)
```

[Разбор связанной реализации](symbols-0154.md#sym-153441)

<a id="sym-153467"></a>

## FPlasticSourceControlMenu::AddViewBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 43 · prototype

```
void FPlasticSourceControlMenu::AddViewBranches(FToolMenuSection & Menu)
```

[Разбор связанной реализации](symbols-0154.md#sym-153444)

<a id="sym-153468"></a>

## FPlasticSourceControlMenu::AddViewChangesets

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 44 · prototype

```
void FPlasticSourceControlMenu::AddViewChangesets(FToolMenuSection & Menu)
```

[Разбор связанной реализации](symbols-0154.md#sym-153445)

<a id="sym-153469"></a>

## FPlasticSourceControlMenu::AddViewLocks

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 45 · prototype

```
void FPlasticSourceControlMenu::AddViewLocks(FToolMenuSection & Menu)
```

[Разбор связанной реализации](symbols-0154.md#sym-153446)

<a id="sym-153470"></a>

## FPlasticSourceControlMenu::ExtendToolbarWithStatusBarWidget

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 48 · prototype

```
void FPlasticSourceControlMenu::ExtendToolbarWithStatusBarWidget()
```

[Разбор связанной реализации](symbols-0154.md#sym-153412)

Комментарий исходника

```
Extends the UE5 toolbar with a status bar widget to display the current branch and open the branch tab
```

<a id="sym-153471"></a>

## FPlasticSourceControlMenu::ExtendRevisionControlMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 51 · prototype

```
void FPlasticSourceControlMenu::ExtendRevisionControlMenu()
```

[Разбор связанной реализации](symbols-0154.md#sym-153413)

Комментарий исходника

```
Extends the main Revision Control menu from the toolbar at the bottom-right.
```

<a id="sym-153472"></a>

## FPlasticSourceControlMenu::ExtendAssetContextMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 53 · prototype

```
void FPlasticSourceControlMenu::ExtendAssetContextMenu()
```

[Разбор связанной реализации](symbols-0154.md#sym-153414)

Комментарий исходника

```
Extends the content browser asset context menu with Admin revision control options.
```

<a id="sym-153473"></a>

## FPlasticSourceControlMenu::GeneratePlasticAssetContextMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 55 · prototype

```
void FPlasticSourceControlMenu::GeneratePlasticAssetContextMenu(FMenuBuilder & MenuBuilder,TArray<FAssetData> InAssetObjectPaths)
```

[Разбор связанной реализации](symbols-0154.md#sym-153416)

Комментарий исходника

```
Called to generate concert asset context menu.
```

<a id="sym-153474"></a>

## FPlasticSourceControlMenu::CanRemoveLocks

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 57 · prototype

```
bool FPlasticSourceControlMenu::CanRemoveLocks(TArray<FPlasticSourceControlLockRef> InSelectedLocks) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153418)

<a id="sym-153475"></a>

## FPlasticSourceControlMenu::CanReleaseLocks

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 58 · prototype

```
bool FPlasticSourceControlMenu::CanReleaseLocks(TArray<FPlasticSourceControlLockRef> InSelectedLocks) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153417)

<a id="sym-153476"></a>

## FPlasticSourceControlMenu::ExecuteRemoveLocks

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 59 · prototype

```
void FPlasticSourceControlMenu::ExecuteRemoveLocks(TArray<FPlasticSourceControlLockRef> InSelectedLocks)
```

[Разбор связанной реализации](symbols-0154.md#sym-153420)

<a id="sym-153477"></a>

## FPlasticSourceControlMenu::ExecuteReleaseLocks

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 60 · prototype

```
void FPlasticSourceControlMenu::ExecuteReleaseLocks(TArray<FPlasticSourceControlLockRef> InSelectedLocks)
```

[Разбор связанной реализации](symbols-0154.md#sym-153419)

<a id="sym-153478"></a>

## FPlasticSourceControlMenu::ExecuteUnlock

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 61 · prototype

```
void FPlasticSourceControlMenu::ExecuteUnlock(TArray<FPlasticSourceControlLockRef> && InSelectedLocks,const bool bInRemove)
```

[Разбор связанной реализации](symbols-0154.md#sym-153421)

<a id="sym-153479"></a>

## FPlasticSourceControlMenu::OnSyncAllOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 78 · prototype

```
void FPlasticSourceControlMenu::OnSyncAllOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0154.md#sym-153438)

Комментарий исходника

```
Delegates called when a source control operation has completed
```

<a id="sym-153480"></a>

## FPlasticSourceControlMenu::OnRevertAllOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 79 · prototype

```
void FPlasticSourceControlMenu::OnRevertAllOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0154.md#sym-153439)

<a id="sym-153481"></a>

## FPlasticSourceControlMenu::OnSourceControlOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlMenu.h, строка 81 · prototype

```
void FPlasticSourceControlMenu::OnSourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0154.md#sym-153440)

Комментарий исходника

```
Generic delegate and notification handler
```

<a id="sym-153482"></a>

## FPlasticSourceControlModule::StartupModule

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.cpp, строка 14 · function

```
void FPlasticSourceControlModule::StartupModule()
```

AST · строки 14–26

```
17 Вызывает IPlasticSourceControlWorker::RegisterWorkers(PlasticSourceControlProvider)
20 Вызывает IModularFeatures::Get().RegisterModularFeature("SourceControl", &PlasticSourceControlProvider)
23 Вызывает PlasticSourceControlBranchesWindow.Register()
24 Вызывает PlasticSourceControlChangesetsWindow.Register()
25 Вызывает PlasticSourceControlLocksWindow.Register()
```

<a id="sym-153483"></a>

## FPlasticSourceControlModule::ShutdownModule

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.cpp, строка 28 · function

```
void FPlasticSourceControlModule::ShutdownModule()
```

AST · строки 28–39

```
31 Вызывает PlasticSourceControlProvider.Close()
33 Вызывает PlasticSourceControlBranchesWindow.Unregister()
34 Вызывает PlasticSourceControlChangesetsWindow.Unregister()
35 Вызывает PlasticSourceControlLocksWindow.Unregister()
38 Вызывает IModularFeatures::Get().UnregisterModularFeature("SourceControl", &PlasticSourceControlProvider)
```

<a id="sym-153484"></a>

## FPlasticSourceControlModule::Get

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.cpp, строка 41 · function

```
FPlasticSourceControlModule & FPlasticSourceControlModule::Get()
```

Границы Ctags · строки 41–44

```
43 Возвращает FModuleManager::GetModuleChecked<FPlasticSourceControlModule>("PlasticSourceControl")
```

<a id="sym-153485"></a>

## FPlasticSourceControlModule::IsLoaded

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.cpp, строка 46 · function

```
bool FPlasticSourceControlModule::IsLoaded()
```

AST · строки 46–49

```
48 Возвращает FModuleManager::Get().IsModuleLoaded("PlasticSourceControl")
```

<a id="sym-153486"></a>

## FPlasticSourceControlModule::GetPlugin

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.cpp, строка 51 · function

```
const TSharedPtr<IPlugin> FPlasticSourceControlModule::GetPlugin()
```

AST · строки 51–54

```
53 Возвращает IPluginManager::Get().FindPlugin(TEXT("PlasticSourceControl"))
53 Операция — ;
```

<a id="sym-153487"></a>

## IMPLEMENT_MODULE

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.cpp, строка 56 · prototype

```
IMPLEMENT_MODULE(FPlasticSourceControlModule,PlasticSourceControl)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-153488"></a>

## FPlasticSourceControlModule::StartupModule

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.h, строка 24 · prototype

```
void FPlasticSourceControlModule::StartupModule()
```

[Разбор связанной реализации](symbols-0154.md#sym-153482)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-153489"></a>

## FPlasticSourceControlModule::ShutdownModule

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.h, строка 25 · prototype

```
void FPlasticSourceControlModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0154.md#sym-153483)

<a id="sym-153490"></a>

## FPlasticSourceControlModule::GetProvider

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.h, строка 28 · function

```
FPlasticSourceControlProvider & FPlasticSourceControlModule::GetProvider()
```

Границы Ctags · строки 28–31

```
30 Возвращает PlasticSourceControlProvider
```

<a id="sym-153491"></a>

## FPlasticSourceControlModule::GetProvider

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.h, строка 32 · function

```
const FPlasticSourceControlProvider & FPlasticSourceControlModule::GetProvider() const
```

Границы Ctags · строки 32–35

```
34 Возвращает PlasticSourceControlProvider
```

<a id="sym-153492"></a>

## FPlasticSourceControlModule::GetWorkspaceCreation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.h, строка 38 · function

```
FPlasticSourceControlWorkspaceCreation & FPlasticSourceControlModule::GetWorkspaceCreation()
```

Границы Ctags · строки 38–41

```
40 Возвращает PlasticSourceControlWorkspaceCreation
```

<a id="sym-153493"></a>

## FPlasticSourceControlModule::GetBranchesWindow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.h, строка 43 · function

```
FPlasticSourceControlBranchesWindow & FPlasticSourceControlModule::GetBranchesWindow()
```

Границы Ctags · строки 43–46

```
45 Возвращает PlasticSourceControlBranchesWindow
```

<a id="sym-153494"></a>

## FPlasticSourceControlModule::GetChangesetsWindow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.h, строка 48 · function

```
FPlasticSourceControlChangesetsWindow & FPlasticSourceControlModule::GetChangesetsWindow()
```

Границы Ctags · строки 48–51

```
50 Возвращает PlasticSourceControlChangesetsWindow
```

<a id="sym-153495"></a>

## FPlasticSourceControlModule::GetLocksWindow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.h, строка 53 · function

```
FPlasticSourceControlLocksWindow & FPlasticSourceControlModule::GetLocksWindow()
```

Границы Ctags · строки 53–56

```
55 Возвращает PlasticSourceControlLocksWindow
```

<a id="sym-153496"></a>

## FPlasticSourceControlModule::Get

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.h, строка 64 · prototype

```
FPlasticSourceControlModule & FPlasticSourceControlModule::Get()
```

[Разбор связанной реализации](symbols-0154.md#sym-153484)

Комментарий исходника

```
Singleton-like access to this module's interface.  This is just for convenience!
Beware of calling this during the shutdown phase, though.  Your module might have been unloaded already.

@return Returns singleton instance, asserts if the module is not loaded yet or unloaded already.
```

<a id="sym-153497"></a>

## FPlasticSourceControlModule::IsLoaded

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.h, строка 69 · prototype

```
bool FPlasticSourceControlModule::IsLoaded()
```

[Разбор связанной реализации](symbols-0154.md#sym-153485)

Комментарий исходника

```
Checks whether the module is currently loaded.
```

<a id="sym-153498"></a>

## FPlasticSourceControlModule::GetPlugin

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlModule.h, строка 76 · prototype

```
const TSharedPtr<class IPlugin> FPlasticSourceControlModule::GetPlugin()
```

[Разбор связанной реализации](symbols-0154.md#sym-153486)

Комментарий исходника

```
Finds information of the plugin.

@return	 Pointer to the plugin's information, or nullptr.
```

<a id="sym-153499"></a>

## InstantiateWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 35 · function

```
FPlasticSourceControlWorkerRef InstantiateWorker(FPlasticSourceControlProvider & PlasticSourceControlProvider)
```

AST · строки 35–38

```
37 Возвращает MakeShareable(new Type(PlasticSourceControlProvider))
```

<a id="sym-153500"></a>

## IPlasticSourceControlWorker::RegisterWorkers

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 40 · function

```
void IPlasticSourceControlWorker::RegisterWorkers(FPlasticSourceControlProvider & PlasticSourceControlProvider)
```

AST · строки 40–82

```
43 Вызывает PlasticSourceControlProvider.RegisterWorker("Connect", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticConnectWorker>))
44 Вызывает PlasticSourceControlProvider.RegisterWorker("CheckOut", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticCheckOutWorker>))
45 Вызывает PlasticSourceControlProvider.RegisterWorker("UpdateStatus", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticUpdateStatusWorker>))
46 Вызывает PlasticSourceControlProvider.RegisterWorker("MarkForAdd", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticMarkForAddWorker>))
47 Вызывает PlasticSourceControlProvider.RegisterWorker("Delete", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticDeleteWorker>))
48 Вызывает PlasticSourceControlProvider.RegisterWorker("Revert", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticRevertWorker>))
49 Вызывает PlasticSourceControlProvider.RegisterWorker("RevertUnchanged", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticRevertUnchangedWorker>))
50 Вызывает PlasticSourceControlProvider.RegisterWorker("RevertAll", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticRevertAllWorker>))
51 Вызывает PlasticSourceControlProvider.RegisterWorker("RevertToRevision", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticRevertToRevisionWorker>))
52 Вызывает PlasticSourceControlProvider.RegisterWorker("SwitchToPartialWorkspace", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticSwitchToPartialWorkspaceWorker>))
53 Вызывает PlasticSourceControlProvider.RegisterWorker("GetLocks", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticGetLocksWorker>))
54 Вызывает PlasticSourceControlProvider.RegisterWorker("Unlock", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticUnlockWorker>))
55 Вызывает PlasticSourceControlProvider.RegisterWorker("GetBranches", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticGetBranchesWorker>))
56 Вызывает PlasticSourceControlProvider.RegisterWorker("Switch", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticSwitchWorker>))
57 Вызывает PlasticSourceControlProvider.RegisterWorker("Merge", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticMergeBranchWorker>))
58 Вызывает PlasticSourceControlProvider.RegisterWorker("CreateBranch", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticCreateBranchWorker>))
59 Вызывает PlasticSourceControlProvider.RegisterWorker("RenameBranch", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticRenameBranchWorker>))
60 Вызывает PlasticSourceControlProvider.RegisterWorker("DeleteBranches", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticDeleteBranchesWorker>))
61 Вызывает PlasticSourceControlProvider.RegisterWorker("GetChangesets", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticGetChangesetsWorker>))
62 Вызывает PlasticSourceControlProvider.RegisterWorker("GetChangesetFiles", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticGetChangesetFilesWorker>))
63 Вызывает PlasticSourceControlProvider.RegisterWorker("MakeWorkspace", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticMakeWorkspaceWorker>))
64 Вызывает PlasticSourceControlProvider.RegisterWorker("Sync", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticSyncWorker>))
65 Вызывает PlasticSourceControlProvider.RegisterWorker("SyncAll", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticSyncWorker>))
66 Вызывает PlasticSourceControlProvider.RegisterWorker("CheckIn", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticCheckInWorker>))
67 Вызывает PlasticSourceControlProvider.RegisterWorker("Copy", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticCopyWorker>))
68 Вызывает PlasticSourceControlProvider.RegisterWorker("Resolve", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticResolveWorker>))
70 Вызывает PlasticSourceControlProvider.RegisterWorker("UpdateChangelistsStatus", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticGetPendingChangelistsWorker>))
71 Вызывает PlasticSourceControlProvider.RegisterWorker("NewChangelist", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticNewChangelistWorker>))
72 Вызывает PlasticSourceControlProvider.RegisterWorker("DeleteChangelist", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticDeleteChangelistWorker>))
73 Вызывает PlasticSourceControlProvider.RegisterWorker("EditChangelist", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticEditChangelistWorker>))
74 Вызывает PlasticSourceControlProvider.RegisterWorker("MoveToChangelist", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticReopenWorker>))
76 Вызывает PlasticSourceControlProvider.RegisterWorker("Shelve", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticShelveWorker>))
77 Вызывает PlasticSourceControlProvider.RegisterWorker("Unshelve", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticUnshelveWorker>))
78 Вызывает PlasticSourceControlProvider.RegisterWorker("DeleteShelved", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticDeleteShelveWorker>))
80 Вызывает PlasticSourceControlProvider.RegisterWorker("GetChangelistDetails", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticGetChangelistDetailsWorker>))
81 Вызывает PlasticSourceControlProvider.RegisterWorker("GetFile", FGetPlasticSourceControlWorker::CreateStatic(&InstantiateWorker<FPlasticGetFileWorker>))
```

<a id="sym-153501"></a>

## FPlasticRevertUnchanged::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 85 · function

```
FName FPlasticRevertUnchanged::GetName() const
```

AST · строки 85–88

```
87 Возвращает "RevertUnchanged"
```

<a id="sym-153502"></a>

## FPlasticRevertUnchanged::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 90 · function

```
FText FPlasticRevertUnchanged::GetInProgressString() const
```

AST · строки 90–93

```
92 Возвращает LOCTEXT("SourceControl_RevertUnchanged", "Reverting unchanged file(s) in Revision Control...")
```

<a id="sym-153503"></a>

## FPlasticSyncAll::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 95 · function

```
FName FPlasticSyncAll::GetName() const
```

AST · строки 95–98

```
97 Возвращает "SyncAll"
```

<a id="sym-153504"></a>

## FPlasticSyncAll::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 100 · function

```
FText FPlasticSyncAll::GetInProgressString() const
```

AST · строки 100–108

```
102 Если (!Revision.IsEmpty())
104   Возвращает FText::Format(LOCTEXT("SourceControl_SyncAll", "Switching the workspace to changeset {0}..."), FText::FromString(Revision))
107 Возвращает FSync::GetInProgressString()
```

<a id="sym-153505"></a>

## FPlasticRevertAll::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 110 · function

```
FName FPlasticRevertAll::GetName() const
```

AST · строки 110–113

```
112 Возвращает "RevertAll"
```

<a id="sym-153506"></a>

## FPlasticRevertAll::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 115 · function

```
FText FPlasticRevertAll::GetInProgressString() const
```

AST · строки 115–118

```
117 Возвращает LOCTEXT("SourceControl_RevertAll", "Reverting checked-out file(s) in Revision Control...")
```

<a id="sym-153507"></a>

## FPlasticRevertToRevision::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 120 · function

```
FName FPlasticRevertToRevision::GetName() const
```

AST · строки 120–123

```
122 Возвращает "RevertToRevision"
```

<a id="sym-153508"></a>

## FPlasticRevertToRevision::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 125 · function

```
FText FPlasticRevertToRevision::GetInProgressString() const
```

AST · строки 125–128

```
127 Возвращает FText::Format(LOCTEXT("SourceControl_RevertToRevision", "Reverting selected file(s) to revision {0}..."), FText::AsNumber(ChangesetId))
```

<a id="sym-153509"></a>

## FPlasticMakeWorkspace::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 130 · function

```
FName FPlasticMakeWorkspace::GetName() const
```

AST · строки 130–133

```
132 Возвращает "MakeWorkspace"
```

<a id="sym-153510"></a>

## FPlasticMakeWorkspace::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 135 · function

```
FText FPlasticMakeWorkspace::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_MakeWorkspace", "Creating a new Repository and Workspace...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает LOCTEXT("SourceControl_MakeWorkspace", "Creating a new Repository and Workspace...")
```

<a id="sym-153511"></a>

## FPlasticSwitchToPartialWorkspace::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 140 · function

```
FName FPlasticSwitchToPartialWorkspace::GetName() const
```

AST · строки 140–143

```
142 Возвращает "SwitchToPartialWorkspace"
```

<a id="sym-153512"></a>

## FPlasticSwitchToPartialWorkspace::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 145 · function

```
FText FPlasticSwitchToPartialWorkspace::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_SwitchToPartialWorkspace", "Switching to a Partial/Gluon Workspace...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает LOCTEXT("SourceControl_SwitchToPartialWorkspace", "Switching to a Partial/Gluon Workspace...")
```

<a id="sym-153513"></a>

## FPlasticGetLocks::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 150 · function

```
FName FPlasticGetLocks::GetName() const
```

AST · строки 150–153

```
152 Возвращает "GetLocks"
```

<a id="sym-153514"></a>

## FPlasticGetLocks::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 155 · function

```
FText FPlasticGetLocks::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_GetLocks", "Getting the list of locks...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает LOCTEXT("SourceControl_GetLocks", "Getting the list of locks...")
```

<a id="sym-153515"></a>

## FPlasticUnlock::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 160 · function

```
FName FPlasticUnlock::GetName() const
```

AST · строки 160–163

```
162 Возвращает "Unlock"
```

<a id="sym-153516"></a>

## FPlasticUnlock::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 165 · function

```
FText FPlasticUnlock::GetInProgressString() const
```

AST · строки 165–171

```
167 Если (bRemove)
168   Возвращает LOCTEXT("SourceControl_Unlock_Remove", "Removing Lock(s)...")
169 Иначе
170   Возвращает LOCTEXT("SourceControl_Unlock_Release", "Releasing Lock(s)...")
```

<a id="sym-153517"></a>

## FPlasticGetBranches::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 173 · function

```
FName FPlasticGetBranches::GetName() const
```

AST · строки 173–176

```
175 Возвращает "GetBranches"
```

<a id="sym-153518"></a>

## FPlasticGetBranches::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 178 · function

```
FText FPlasticGetBranches::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_GetBranches", "Getting the list of branches...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает LOCTEXT("SourceControl_GetBranches", "Getting the list of branches...")
```

<a id="sym-153519"></a>

## FPlasticSwitch::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 183 · function

```
FName FPlasticSwitch::GetName() const
```

AST · строки 183–186

```
185 Возвращает "Switch"
```

<a id="sym-153520"></a>

## FPlasticSwitch::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 188 · function

```
FText FPlasticSwitch::GetInProgressString() const
```

AST · строки 188–191

```
190 Возвращает FText::Format(LOCTEXT("SourceControl_SwitchToBranch", "Switching the workspace to branch {0}..."), FText::FromString(BranchName))
```

<a id="sym-153521"></a>

## FPlasticMergeBranch::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 193 · function

```
FName FPlasticMergeBranch::GetName() const
```

AST · строки 193–196

```
195 Возвращает "Merge"
```

<a id="sym-153522"></a>

## FPlasticMergeBranch::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 198 · function

```
FText FPlasticMergeBranch::GetInProgressString() const
```

AST · строки 198–201

```
200 Возвращает FText::Format(LOCTEXT("SourceControl_MergeBranch", "Merging branch {0} to the current one..."), FText::FromString(BranchName))
```

<a id="sym-153523"></a>

## FPlasticCreateBranch::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 203 · function

```
FName FPlasticCreateBranch::GetName() const
```

AST · строки 203–206

```
205 Возвращает "CreateBranch"
```

<a id="sym-153524"></a>

## FPlasticCreateBranch::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 208 · function

```
FText FPlasticCreateBranch::GetInProgressString() const
```

AST · строки 208–211

```
210 Возвращает FText::Format(LOCTEXT("SourceControl_CreateBranch", "Creating new child branch {0}..."), FText::FromString(BranchName))
```

<a id="sym-153525"></a>

## FPlasticRenameBranch::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 214 · function

```
FName FPlasticRenameBranch::GetName() const
```

AST · строки 214–217

```
216 Возвращает "RenameBranch"
```

<a id="sym-153526"></a>

## FPlasticRenameBranch::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 219 · function

```
FText FPlasticRenameBranch::GetInProgressString() const
```

AST · строки 219–222

```
221 Возвращает FText::Format(LOCTEXT("SourceControl_RenameBranch", "Renaming the branch {0} to {1}..."), FText::FromString(OldName), FText::FromString(NewName))
```

<a id="sym-153527"></a>

## FPlasticDeleteBranches::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 224 · function

```
FName FPlasticDeleteBranches::GetName() const
```

AST · строки 224–227

```
226 Возвращает "DeleteBranches"
```

<a id="sym-153528"></a>

## FPlasticDeleteBranches::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 229 · function

```
FText FPlasticDeleteBranches::GetInProgressString() const
```

AST · строки 229–232

```
231 Возвращает FText::Format(LOCTEXT("SourceControl_DeleteBranches", "Deleting branch(es) {0}..."), FText::FromString(BranchNames[0]))
```

<a id="sym-153529"></a>

## FPlasticGetChangesets::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 234 · function

```
FName FPlasticGetChangesets::GetName() const
```

AST · строки 234–237

```
236 Возвращает "GetChangesets"
```

<a id="sym-153530"></a>

## FPlasticGetChangesets::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 239 · function

```
FText FPlasticGetChangesets::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_GetChangesets", "Getting the list of changesets...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает LOCTEXT("SourceControl_GetChangesets", "Getting the list of changesets...")
```

<a id="sym-153531"></a>

## FPlasticGetChangesetFiles::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 244 · function

```
FName FPlasticGetChangesetFiles::GetName() const
```

AST · строки 244–247

```
246 Возвращает "GetChangesetFiles"
```

<a id="sym-153532"></a>

## FPlasticGetChangesetFiles::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 249 · function

```
FText FPlasticGetChangesetFiles::GetInProgressString() const
```

AST · строки 249–252

```
251 Возвращает FText::Format(LOCTEXT("SourceControl_GetChangesetFiles", "Getting the list of files in changeset {0}..."), FText::AsNumber(Changeset->ChangesetId))
```

<a id="sym-153533"></a>

## AreAllFiles

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 255 · function

```
bool AreAllFiles(const TArray<FString> & InFiles)
```

AST · строки 255–263

```
257 Перебор — for (const FString& File : InFiles)
259   Если (File.IsEmpty() || File[File.Len() - 1] == TEXT('/'))
260     Возвращает false
262 Возвращает true
```

<a id="sym-153534"></a>

## FPlasticConnectWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 266 · function

```
FName FPlasticConnectWorker::GetName() const
```

AST · строки 266–269

```
268 Возвращает "Connect"
```

<a id="sym-153535"></a>

## FPlasticConnectWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 271 · function

```
bool FPlasticConnectWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 271–330

```
273 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticConnectWorker::Execute)
275 Вызывает check(InCommand.Operation->GetName() == GetName())
276 Объявляет — TSharedRef<FConnect, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FConnect>(InCommand.Operation);
278 Если (GetProvider().IsPlasticAvailable())
281   Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::GetWorkspaceName(InCommand.PathToWorkspaceRoot, InCommand.WorkspaceName, InCommand.ErrorMessages)
282   Если (InCommand.bCommandSuccessful)
285     Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCheckConnection(InCommand.WorkspaceSelector, InCommand.BranchName, InCommand.RepositoryName, InCommand.ServerUrl, InCommand.InfoMessages, InCommand.ErrorMessages)
286     Если (InCommand.bCommandSuccessful)
288       Вызывает InCommand.InfoMessages.Add(TEXT("Connected successfully"))
293       Если (!PlasticSourceControlShell::GetShellIsWarmedUp() && GetProvider().AccessSettings().GetUpdateStatusAtStartup())
295         Вызывает PlasticSourceControlShell::SetShellIsWarmedUp()
296         Объявляет — TArray<FString> ContentDir;
297         Вызывает ContentDir.Add(FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir()))
298         Вызывает PlasticSourceControlUtils::RunUpdateStatus(ContentDir, PlasticSourceControlUtils::EStatusSearchType::All, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
301     Иначе
303       Если (InCommand.ErrorMessages.Num() > 0)
305         Вызывает Operation->SetErrorText(FText::FromString(InCommand.ErrorMessages[0]))
307       Иначе
309         Объявляет — const FText ErrorText(LOCTEXT("FailedToConnect", "Failed to connect to the Unity Version Control (formerly Plastic SCM) server."));
310         Вызывает Operation->SetErrorText(ErrorText)
311         Вызывает InCommand.ErrorMessages.Add(ErrorText.ToString())
315   Иначе
317     Объявляет — const FText ErrorText(LOCTEXT("NotAPlasticRepository", "Failed to enable Unity Version Control (formerly Plastic SCM). You need to create a workspace for the project first."));
318     Вызывает Operation->SetErrorText(ErrorText)
319     Вызывает InCommand.ErrorMessages.Add(ErrorText.ToString())
322 Иначе
324   Объявляет — const FText ErrorText(LOCTEXT("PlasticScmCliUnavaillable", "Failed to launch Unity Version Control (formerly Plastic SCM) 'cm' command line tool. You need to install it and make sure it is correctly configured with your credentials."));
325   Вызывает Operation->SetErrorText(ErrorText)
326   Вызывает InCommand.ErrorMessages.Add(ErrorText.ToString())
329 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153536"></a>

## FPlasticConnectWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 332 · function

```
bool FPlasticConnectWorker::UpdateStates()
```

AST · строки 332–337

```
334 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticConnectWorker::UpdateStates)
336 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153537"></a>

## UpdateChangelistState

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 340 · function

```
void UpdateChangelistState(FPlasticSourceControlProvider & SCCProvider,const FPlasticSourceControlChangelist & InChangelist,const TArray<FPlasticSourceControlState> & InStates)
```

AST · строки 340–363

```
342 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlastic::UpdateChangelistState)
344 Если (InChangelist.IsInitialized())
346   Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = SCCProvider.GetStateInternal(InChangelist);
348   Перебор — for (const FPlasticSourceControlState& InState : InStates)
350     Если (!InState.IsPendingChanges())
352       Переходит к следующей итерации — continue;
356     Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> State = SCCProvider.GetStateInternal(InState.GetFilename());
357     Вызывает ChangelistState->Files.AddUnique(State)
360     Записывает в State->Changelist значение InChangelist
```

<a id="sym-153538"></a>

## FPlasticCheckOutWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 366 · function

```
FName FPlasticCheckOutWorker::GetName() const
```

AST · строки 366–369

```
368 Возвращает "CheckOut"
```

<a id="sym-153539"></a>

## FPlasticCheckOutWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 371 · function

```
bool FPlasticCheckOutWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 371–391

```
373 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticCheckOutWorker::Execute)
375 Вызывает check(InCommand.Operation->GetName() == GetName())
377 Если (!GetProvider().IsPartialWorkspace())
379   Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("checkout"), TArray<FString>(), InCommand.Files, InCommand.InfoMessages, InCommand.ErrorMessages)
381 Иначе
383   Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("partial checkout"), TArray<FString>(), InCommand.Files, InCommand.InfoMessages, InCommand.ErrorMessages)
387 Вызывает PlasticSourceControlUtils::InvalidateLocksCache()
388 Вызывает PlasticSourceControlUtils::RunUpdateStatus(InCommand.Files, PlasticSourceControlUtils::EStatusSearchType::ControlledOnly, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
390 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153540"></a>

## FPlasticCheckOutWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 393 · function

```
bool FPlasticCheckOutWorker::UpdateStates()
```

AST · строки 393–401

```
395 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticCheckOutWorker::UpdateStates)
398 Вызывает UpdateChangelistState(GetProvider(), InChangelist, States)
400 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153541"></a>

## DeleteChangelist

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 403 · function

```
bool DeleteChangelist(const FPlasticSourceControlProvider & PlasticSourceControlProvider,const FPlasticSourceControlChangelist & InChangelist,TArray<FString> & OutResults,TArray<FString> & OutErrorMessages)
```

AST · строки 403–421

```
405 Объявляет — TArray<FString> Parameters;
406 Объявляет — TArray<FString> Files;
407 Если (PlasticSourceControlProvider.GetPlasticScmVersion() < PlasticSourceControlVersions::NewChangelistFileArgs)
409   Вызывает Parameters.Add(TEXT("rm"))
410   Вызывает Files.Add(InChangelist.GetName())
411   Возвращает PlasticSourceControlUtils::RunCommand(TEXT("changelist"), Parameters, Files, OutResults, OutErrorMessages)
413 Иначе
415   Вызывает Parameters.Add(TEXT("delete"))
416   Объявляет — const FScopedTempFile ChangelistNameFile(InChangelist.GetName());
417   Вызывает Parameters.Add(FString::Printf(TEXT("--namefile=\"%s\""), *ChangelistNameFile.GetFilename()))
418   Вызывает UE_LOGF(LogSourceControl, Verbose, "DeleteChangelist(%ls)", *InChangelist.GetName())
419   Возвращает PlasticSourceControlUtils::RunCommand(TEXT("changelist"), Parameters, Files, OutResults, OutErrorMessages)
```

<a id="sym-153542"></a>

## FileNamesFromFileStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 423 · function

```
TArray<FString> FileNamesFromFileStates(const TArray<FSourceControlStateRef> & InFileStates)
```

AST · строки 423–432

```
425 Объявляет — TArray<FString> Files;
426 Вызывает Files.Reserve(InFileStates.Num())
427 Перебор — for (const FSourceControlStateRef& FileState : InFileStates)
429   Вызывает Files.Add(FileState->GetFilename())
431 Возвращает Files
```

<a id="sym-153543"></a>

## GetFilesFromCommand

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 434 · function

```
TArray<FString> GetFilesFromCommand(FPlasticSourceControlProvider & PlasticSourceControlProvider,FPlasticSourceControlCommand & InCommand)
```

AST · строки 434–448

```
436 Объявляет — TArray<FString> Files;
438 Если (InCommand.Changelist.IsInitialized() && InCommand.Files.IsEmpty())
440   Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = PlasticSourceControlProvider.GetStateInternal(InCommand.Changelist);
441   Записывает в Files значение FileNamesFromFileStates(ChangelistState->Files)
443 Иначе
445   Записывает в Files значение InCommand.Files
447 Возвращает Files
```

<a id="sym-153544"></a>

## FPlasticCheckInWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 451 · function

```
FName FPlasticCheckInWorker::GetName() const
```

AST · строки 451–454

```
453 Возвращает "CheckIn"
```

<a id="sym-153545"></a>

## FPlasticCheckInWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 456 · function

```
bool FPlasticCheckInWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 456–544

```
458 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticCheckInWorker::Execute)
460 Вызывает check(InCommand.Operation->GetName() == GetName())
461 Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FCheckIn>(InCommand.Operation);
462 Объявляет — FText Description = Operation->GetDescription();
464 Объявляет — const TArray<FString> Files = GetFilesFromCommand(GetProvider(), InCommand);
466 Если (Files.Num() == 0)
468   Вызывает UE_LOGF(LogSourceControl, Warning, "Checkin: No files provided")
469   Возвращает false
473 Объявляет — TArray<FString> FilesToAdd;
474 Перебор — for (const FString& File : Files)
476   Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> State = GetProvider().GetStateInternal(File);
477   Если (!State->IsSourceControlled())
479     Вызывает FilesToAdd.Add(File)
482 Если (FilesToAdd.Num() > 0)
484   Вызывает UE_LOGF(LogSourceControl, Log, "CheckIn: Adding %d file(s) to source control", FilesToAdd.Num())
485   Если (!GetProvider().IsPartialWorkspace())
487     Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("add"), TArray<FString>(), FilesToAdd, InCommand.InfoMessages, InCommand.ErrorMessages)
489   Иначе
491     Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("partial add"), TArray<FString>(), FilesToAdd, InCommand.InfoMessages, InCommand.ErrorMessages)
495 Если (InCommand.Changelist.IsInitialized())
497   Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = GetProvider().GetStateInternal(InCommand.Changelist);
499   Если (Description.IsEmpty())
501     Записывает в Description значение ChangelistState->GetDescriptionText()
504   Записывает в InChangelist значение InCommand.Changelist
507 Вызывает UE_LOGF(LogSourceControl, Verbose, "CheckIn: %d file(s) Description: '%ls'", Files.Num(), *Description.ToString())
510 Объявляет — const FScopedTempFile CommitMsgFile(Description);
511 Если (!CommitMsgFile.GetFilename().IsEmpty())
513   Объявляет — TArray<FString> Parameters;
514   Вызывает Parameters.Add(FString::Printf(TEXT("--commentsfile=\"%s\""), *CommitMsgFile.GetFilename()))
515   Вызывает Parameters.Add(TEXT("--all"))
516   Если (!GetProvider().IsPartialWorkspace())
520     Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("checkin"), Parameters, Files, InCommand.InfoMessages, InCommand.ErrorMessages)
522   Иначе
524     Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("partial checkin"), Parameters, Files, InCommand.InfoMessages, InCommand.ErrorMessages)
526   Если (InCommand.bCommandSuccessful)
528     Вызывает Operation->SetSuccessMessage(PlasticSourceControlParsers::ParseCheckInResults(InCommand.InfoMessages))
529     Вызывает UE_LOGF(LogSourceControl, Log, "CheckIn successful")
532   Если (InChangelist.IsInitialized() && !InChangelist.IsDefault())
535     Вызывает DeleteChangelist(GetProvider(), InChangelist, InCommand.InfoMessages, InCommand.ErrorMessages)
540 Вызывает PlasticSourceControlUtils::InvalidateLocksCache()
541 Вызывает PlasticSourceControlUtils::RunUpdateStatus(Files, PlasticSourceControlUtils::EStatusSearchType::ControlledOnly, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
543 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153546"></a>

## FPlasticCheckInWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 546 · function

```
bool FPlasticCheckInWorker::UpdateStates()
```

AST · строки 546–599

```
548 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticCheckInWorker::UpdateStates)
551 Если (InChangelist.IsInitialized())
553   Если (InChangelist.IsDefault())
556     Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> DefaultChangelist = GetProvider().GetStateInternal(FPlasticSourceControlChangelist::DefaultChangelist);
557     Вызывает DefaultChangelist->Files.Empty()
559   Иначе
562     Перебор — for (const FPlasticSourceControlState& NewState : States)
564       Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> State = GetProvider().GetStateInternal(NewState.GetFilename());
565       Вызывает State->Changelist.Reset()
568     Вызывает GetProvider().RemoveChangelistFromCache(InChangelist)
571 Иначе
574   Перебор — for (const FPlasticSourceControlState& NewState : States)
576     Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> State = GetProvider().GetStateInternal(NewState.GetFilename());
577     Если (State->Changelist.IsInitialized())
580       Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> PreviousChangelist = GetProvider().GetStateInternal(State->Changelist);
581       Вызывает PreviousChangelist->Files.Remove(State)
583       Вызывает State->Changelist.Reset()
589 Перебор — for (const auto& State : States)
592   Если (!State.IsSourceControlled())
594     Вызывает GetProvider().RemoveFileFromCache(State.GetFilename())
598 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153547"></a>

## FPlasticMarkForAddWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 601 · function

```
FName FPlasticMarkForAddWorker::GetName() const
```

AST · строки 601–604

```
603 Возвращает "MarkForAdd"
```

<a id="sym-153548"></a>

## FPlasticMarkForAddWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 606 · function

```
bool FPlasticMarkForAddWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 606–648

```
608 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticMarkForAddWorker::Execute)
610 Вызывает check(InCommand.Operation->GetName() == GetName())
612 Если (InCommand.Files.Num() > 0)
614   Объявляет — TArray<FString> Parameters;
615   Вызывает Parameters.Add(TEXT("--parents"))
622   Если (AreAllFiles(InCommand.Files))
624     Вызывает Parameters.Add(TEXT("?"))
626   Иначе
628     Вызывает Parameters.Add(TEXT("-R"))
630   Если (!GetProvider().IsPartialWorkspace())
632     Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("add"), Parameters, InCommand.Files, InCommand.InfoMessages, InCommand.ErrorMessages)
634   Иначе
636     Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("partial add"), Parameters, InCommand.Files, InCommand.InfoMessages, InCommand.ErrorMessages)
640   Вызывает PlasticSourceControlUtils::RunUpdateStatus(InCommand.Files, PlasticSourceControlUtils::EStatusSearchType::ControlledOnly, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
642 Иначе
644   Вызывает UE_LOGF(LogSourceControl, Warning, "MarkforAdd: No files provided")
647 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153549"></a>

## FPlasticMarkForAddWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 650 · function

```
bool FPlasticMarkForAddWorker::UpdateStates()
```

AST · строки 650–658

```
652 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticMarkForAddWorker::UpdateStates)
655 Вызывает UpdateChangelistState(GetProvider(), InChangelist, States)
657 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153550"></a>

## FPlasticDeleteWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 660 · function

```
FName FPlasticDeleteWorker::GetName() const
```

AST · строки 660–663

```
662 Возвращает "Delete"
```

<a id="sym-153551"></a>

## FPlasticDeleteWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 665 · function

```
bool FPlasticDeleteWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 665–684

```
667 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticDeleteWorker::Execute)
669 Вызывает check(InCommand.Operation->GetName() == GetName())
671 Если (!GetProvider().IsPartialWorkspace())
673   Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("remove"), TArray<FString>(), InCommand.Files, InCommand.InfoMessages, InCommand.ErrorMessages)
675 Иначе
677   Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("partial remove"), TArray<FString>(), InCommand.Files, InCommand.InfoMessages, InCommand.ErrorMessages)
681 Вызывает PlasticSourceControlUtils::RunUpdateStatus(InCommand.Files, PlasticSourceControlUtils::EStatusSearchType::ControlledOnly, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
683 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153552"></a>

## FPlasticDeleteWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 686 · function

```
bool FPlasticDeleteWorker::UpdateStates()
```

AST · строки 686–694

```
688 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticDeleteWorkers::UpdateStates)
691 Вызывает UpdateChangelistState(GetProvider(), InChangelist, States)
693 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153553"></a>

## FPlasticRevertWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 696 · function

```
FName FPlasticRevertWorker::GetName() const
```

AST · строки 696–699

```
698 Возвращает "Revert"
```

<a id="sym-153554"></a>

## FPlasticRevertWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 701 · function

```
bool FPlasticRevertWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 701–818

```
703 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticRevertWorker::Execute)
705 Вызывает check(InCommand.Operation->GetName() == GetName())
706 Объявляет — TSharedRef<FRevert, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FRevert>(InCommand.Operation);
707 Объявляет — const bool bIsSoftRevert = Operation->IsSoftRevert();
708 Если (bIsSoftRevert && GetProvider().GetPlasticScmVersion() < PlasticSourceControlVersions::UndoCheckoutKeepChanges)
711   Объявляет — FText FailureText = FText::FormatOrdered( LOCTEXT("PlasticUndoKeepChangesVersionError", "Unity Version Control {0} cannot keep changes when undoing the checkout of the selected files. Update to version {1} or above."), FText::FromString(*GetProvider().GetPlasticScmVersion().String), FText::FromString(*PlasticSourceControlVersions::UndoCheckoutKeepChanges.String));
716   Вызывает AsyncTask(ENamedThreads::GameThread, [FailureText] { FMessageLog SourceControlLog("SourceControl"); SourceControlLog.Error(FailureText); SourceControlLog.Notify(); })
723   Возвращает false
726 Объявляет — TArray<FString> Files = GetFilesFromCommand(GetProvider(), InCommand);
728 Объявляет — TArray<FString> LocallyChangedFiles;
729 Объявляет — TArray<FString> CheckedOutFiles;
731 Объявляет — int32 i = 0;
732 Цикл с условием — while (i < Files.Num())
734   Объявляет — FString& File = Files[i];
736   Объявляет — const TSharedRef<const FPlasticSourceControlState, ESPMode::ThreadSafe> State = GetProvider().GetStateInternal(File);
739   Если (!State->CanRevert())
742     Вызывает UE_LOGF(LogSourceControl, Log, "File '%ls' cannot be reverted", *File)
743     Вызывает Files.RemoveAt(i)
744     Переходит к следующей итерации — continue;
746   Операция — i++
748   Если (State->WorkspaceState == EWorkspaceState::Changed)
750     Вызывает LocallyChangedFiles.Add(State->LocalFilename)
752   Иначе
754     Вызывает CheckedOutFiles.Add(State->LocalFilename)
756     Если (State->WorkspaceState == EWorkspaceState::Moved)
758       Объявляет — const FString& MovedFrom = State->MovedFrom;
762       Если (!CheckedOutFiles.FindByPredicate([&MovedFrom](const FString& File) { return File.Equals(MovedFrom, ESearchCase::IgnoreCase); }))
764         Вызывает CheckedOutFiles.Add(MovedFrom)
768       Вызывает IFileManager::Get().Delete(*MovedFrom)
770     Иначе
770       Если (State->WorkspaceState == EWorkspaceState::Added && Operation->ShouldDeleteNewFiles())
772         Вызывает IFileManager::Get().Delete(*File)
777 Записывает в InCommand.bCommandSuccessful значение true
779 Если (LocallyChangedFiles.Num() > 0)
781   Если (!GetProvider().IsPartialWorkspace())
783     Обновляет InCommand.bCommandSuccessful операцией &= с PlasticSourceControlUtils::RunCommand(TEXT("undochange"), TArray<FString>(), LocallyChangedFiles, InCommand.InfoMessages, InCommand.ErrorMessages)
785   Иначе
788     Обновляет InCommand.bCommandSuccessful операцией &= с PlasticSourceControlUtils::RunCommand(TEXT("partial undo"), TArray<FString>(), LocallyChangedFiles, InCommand.InfoMessages, InCommand.ErrorMessages)
792 Если (CheckedOutFiles.Num() > 0)
794   Объявляет — TArray<FString> Parameters;
795   Если (bIsSoftRevert)
797     Вызывает Parameters.Add(TEXT("--keepchanges"))
801   Если (!GetProvider().IsPartialWorkspace())
803     Обновляет InCommand.bCommandSuccessful операцией &= с PlasticSourceControlUtils::RunCommand(TEXT("undocheckout"), Parameters, CheckedOutFiles, InCommand.InfoMessages, InCommand.ErrorMessages)
805   Иначе
807     Обновляет InCommand.bCommandSuccessful операцией &= с PlasticSourceControlUtils::RunCommand(TEXT("partial undocheckout"), Parameters, CheckedOutFiles, InCommand.InfoMessages, InCommand.ErrorMessages)
813 Объявляет — const PlasticSourceControlUtils::EStatusSearchType SearchType = bIsSoftRevert ? PlasticSourceControlUtils::EStatusSearchType::All : PlasticSourceControlUtils::EStatusSearchType::ControlledOnly;
814 Вызывает PlasticSourceControlUtils::InvalidateLocksCache()
815 Вызывает PlasticSourceControlUtils::RunUpdateStatus(Files, SearchType, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
817 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153555"></a>

## FPlasticRevertWorker::Execute::__anone2a4dcce0102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 717 · function

```
FPlasticRevertWorker::Execute::__anone2a4dcce0102
```

Лямбда AST · строки 717–721

```
716 Захват лямбды — [FailureText]
718 Объявляет — FMessageLog SourceControlLog("SourceControl");
719 Вызывает SourceControlLog.Error(FailureText)
720 Вызывает SourceControlLog.Notify()
```

<a id="sym-153556"></a>

## FPlasticRevertWorker::Execute::__anone2a4dcce0202

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 762 · function

```
FPlasticRevertWorker::Execute::__anone2a4dcce0202(const FString& File)
```

Лямбда AST · строки 762–762

```
762 Захват лямбды — [&MovedFrom]
762 Возвращает File.Equals(MovedFrom, ESearchCase::IgnoreCase)
```

<a id="sym-153557"></a>

## FPlasticRevertWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 820 · function

```
bool FPlasticRevertWorker::UpdateStates()
```

AST · строки 820–839

```
822 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticRevertWorker::UpdateStates)
825 Перебор — for (const FPlasticSourceControlState& NewState : States)
827   Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> State = GetProvider().GetStateInternal(NewState.GetFilename());
828   Если (State->Changelist.IsInitialized())
831     Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> PreviousChangelist = GetProvider().GetStateInternal(State->Changelist);
832     Вызывает PreviousChangelist->Files.Remove(State)
834     Вызывает State->Changelist.Reset()
838 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153558"></a>

## GetFilesCheckedOut

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 842 · function

```
TArray<FString> GetFilesCheckedOut(FPlasticSourceControlProvider & InSourceControlProvider,const TArray<FString> & InFiles)
```

AST · строки 842–859

```
844 Объявляет — TArray<FString> MoveableFiles;
845 Вызывает MoveableFiles.Reserve(InFiles.Num())
846 Перебор — for (const auto& File : InFiles)
848   Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> FileState = InSourceControlProvider.GetStateInternal(File);
849   Если (FileState->IsCheckedOutImplementation())
851     Вызывает MoveableFiles.Add(File)
853   Иначе
855     Вызывает UE_LOGF(LogSourceControl, Warning, "GetFilesCheckedOut: File '%ls' is not checked out and cannot be moved to another changelist", *File)
858 Возвращает MoveableFiles
```

<a id="sym-153559"></a>

## FPlasticRevertUnchangedWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 861 · function

```
FName FPlasticRevertUnchangedWorker::GetName() const
```

AST · строки 861–864

```
863 Возвращает "RevertUnchanged"
```

<a id="sym-153560"></a>

## FPlasticRevertUnchangedWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 866 · function

```
bool FPlasticRevertUnchangedWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 866–896

```
868 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticRevertUnchangedWorker::Execute)
870 Вызывает check(InCommand.Operation->GetName() == GetName())
872 Объявляет — TArray<FString> Parameters;
873 Вызывает Parameters.Add(TEXT("-R"))
876 Объявляет — TArray<FString> FilesFromCommand = GetFilesFromCommand(GetProvider(), InCommand);
877 Объявляет — TArray<FString> Files = GetFilesCheckedOut(GetProvider(), FilesFromCommand);
878 Если (Files.Num() == 0 && FilesFromCommand.Num() > 0)
881   Возвращает true
885 Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("uncounchanged"), Parameters, Files, InCommand.InfoMessages, InCommand.ErrorMessages)
888 Если (Files.Num() == 0)
890   Вызывает Files.Add(FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir()))
892 Вызывает PlasticSourceControlUtils::InvalidateLocksCache()
893 Вызывает PlasticSourceControlUtils::RunUpdateStatus(Files, PlasticSourceControlUtils::EStatusSearchType::ControlledOnly, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
895 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153561"></a>

## FPlasticRevertUnchangedWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 898 · function

```
bool FPlasticRevertUnchangedWorker::UpdateStates()
```

AST · строки 898–920

```
900 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticRevertUnchangedWorker::UpdateStates)
903 Перебор — for (const FPlasticSourceControlState& NewState : States)
905   Если (!NewState.IsPendingChanges())
907     Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> State = GetProvider().GetStateInternal(NewState.GetFilename());
908     Если (State->Changelist.IsInitialized())
911       Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> PreviousChangelist = GetProvider().GetStateInternal(State->Changelist);
912       Вызывает PreviousChangelist->Files.Remove(State)
914       Вызывает State->Changelist.Reset()
919 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153562"></a>

## FPlasticRevertAllWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 922 · function

```
FName FPlasticRevertAllWorker::GetName() const
```

AST · строки 922–925

```
924 Возвращает "RevertAll"
```

<a id="sym-153563"></a>

## FPlasticRevertAllWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 927 · function

```
bool FPlasticRevertAllWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 927–991

```
929 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticRevertAllWorker::Execute)
931 Вызывает check(InCommand.Operation->GetName() == GetName())
932 Объявляет — TSharedRef<FPlasticRevertAll, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPlasticRevertAll>(InCommand.Operation);
936 Объявляет — TArray<FPlasticSourceControlState> TempStates;
937 Объявляет — TArray<FString> ContentDir;
938 Вызывает ContentDir.Add(FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir()))
939 Вызывает PlasticSourceControlUtils::RunUpdateStatus(ContentDir, PlasticSourceControlUtils::EStatusSearchType::All, false, InCommand.ErrorMessages, TempStates, InCommand.ChangesetNumber)
941 Перебор — for (auto& State : TempStates)
943   Если (State.CanRevert())
945     Если (State.WorkspaceState == EWorkspaceState::Added && Operation->ShouldDeleteNewFiles())
947       Вызывает IFileManager::Get().Delete(*State.GetFilename())
951     Вызывает Operation->UpdatedFiles.Add(MoveTemp(State.LocalFilename))
953     Если (State.WorkspaceState == EWorkspaceState::Moved)
957       Вызывает Operation->UpdatedFiles.Add(MoveTemp(State.MovedFrom))
960       Вызывает IFileManager::Get().Delete(*State.MovedFrom)
966 Объявляет — TArray<FString> Results;
967 Объявляет — TArray<FString> Parameters;
968 Вызывает Parameters.Add(TEXT("--all"))
970 Если (!GetProvider().IsPartialWorkspace())
972   Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("undocheckout"), Parameters, TArray<FString>(), Results, InCommand.ErrorMessages)
974 Иначе
976   Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("partial undocheckout"), Parameters, TArray<FString>(), Results, InCommand.ErrorMessages)
984 Если (Operation->UpdatedFiles.Num())
986   Вызывает PlasticSourceControlUtils::InvalidateLocksCache()
987   Вызывает PlasticSourceControlUtils::RunUpdateStatus(Operation->UpdatedFiles, PlasticSourceControlUtils::EStatusSearchType::ControlledOnly, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
990 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153564"></a>

## FPlasticRevertAllWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 993 · function

```
bool FPlasticRevertAllWorker::UpdateStates()
```

AST · строки 993–1015

```
995 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticRevertAllWorker::UpdateStates)
998 Перебор — for (const FPlasticSourceControlState& NewState : States)
1000   Если (!NewState.IsPendingChanges())
1002     Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> State = GetProvider().GetStateInternal(NewState.GetFilename());
1003     Если (State->Changelist.IsInitialized())
1006       Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> PreviousChangelist = GetProvider().GetStateInternal(State->Changelist);
1007       Вызывает PreviousChangelist->Files.Remove(State)
1009       Вызывает State->Changelist.Reset()
1014 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153565"></a>

## FPlasticRevertToRevisionWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1017 · function

```
FName FPlasticRevertToRevisionWorker::GetName() const
```

AST · строки 1017–1020

```
1019 Возвращает "RevertToRevision"
```

<a id="sym-153566"></a>

## FPlasticRevertToRevisionWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1022 · function

```
bool FPlasticRevertToRevisionWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1022–1047

```
1024 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticRevertToRevisionWorker::Execute)
1026 Вызывает check(InCommand.Operation->GetName() == GetName())
1027 Объявляет — TSharedRef<FPlasticRevertToRevision, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPlasticRevertToRevision>(InCommand.Operation);
1029 Записывает в InCommand.bCommandSuccessful значение true
1030 Перебор — for (const FString& File : InCommand.Files)
1032   Объявляет — TArray<FString> Parameters;
1033   Вызывает Parameters.Add(FString::Printf(TEXT("\"%s#cs:%d\""), *File, Operation->ChangesetId))
1035   Обновляет InCommand.bCommandSuccessful операцией &= с PlasticSourceControlUtils::RunCommand(TEXT("revert"), Parameters, TArray<FString>(), InCommand.InfoMessages, InCommand.ErrorMessages)
1038 Если (InCommand.bCommandSuccessful)
1040   Записывает в Operation->UpdatedFiles значение InCommand.Files
1044 Вызывает PlasticSourceControlUtils::RunUpdateStatus(InCommand.Files, PlasticSourceControlUtils::EStatusSearchType::ControlledOnly, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
1046 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153567"></a>

## FPlasticRevertToRevisionWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1049 · function

```
bool FPlasticRevertToRevisionWorker::UpdateStates()
```

AST · строки 1049–1052

```
1051 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153568"></a>

## FPlasticMakeWorkspaceWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1054 · function

```
FName FPlasticMakeWorkspaceWorker::GetName() const
```

AST · строки 1054–1057

```
1056 Возвращает "MakeWorkspace"
```

<a id="sym-153569"></a>

## FPlasticMakeWorkspaceWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1059 · function

```
bool FPlasticMakeWorkspaceWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1059–1094

```
1061 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticMakeWorkspaceWorker::Execute)
1063 Вызывает check(InCommand.Operation->GetName() == GetName())
1064 Объявляет — TSharedRef<FPlasticMakeWorkspace, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPlasticMakeWorkspace>(InCommand.Operation);
1067 Объявляет — TArray<FString> Parameters;
1068 Вызывает Parameters.Add(Operation->ServerUrl)
1069 Вызывает Parameters.Add(Operation->RepositoryName)
1071 Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("makerepository"), Parameters, TArray<FString>(), InCommand.InfoMessages, InCommand.ErrorMessages)
1073 Если (InCommand.ErrorMessages.Contains(TEXT("Can't resolve DNS entry for cloud.plasticscm.com")))
1075   Вызывает InCommand.ErrorMessages.Add(TEXT("Invalid cloud organization name."))
1078 Если (InCommand.bCommandSuccessful)
1080   Объявляет — TArray<FString> Parameters;
1081   Вызывает Parameters.Add(Operation->WorkspaceName)
1082   Вызывает Parameters.Add(TEXT("."))
1083   Вызывает Parameters.Add(FString::Printf(TEXT("--repository=rep:%s@repserver:%s"), *Operation->RepositoryName, *Operation->ServerUrl))
1084   Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("makeworkspace"), Parameters, TArray<FString>(), InCommand.InfoMessages, InCommand.ErrorMessages)
1086 Если (InCommand.bCommandSuccessful && Operation->bPartialWorkspace)
1088   Объявляет — TArray<FString> Parameters;
1089   Вызывает Parameters.Add(TEXT("update"))
1090   Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("partial"), Parameters, TArray<FString>(), InCommand.InfoMessages, InCommand.ErrorMessages)
1093 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153570"></a>

## FPlasticMakeWorkspaceWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1096 · function

```
bool FPlasticMakeWorkspaceWorker::UpdateStates()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1096–1099

```
1098 Возвращает false
```

<a id="sym-153571"></a>

## FPlasticSwitchToPartialWorkspaceWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1101 · function

```
FName FPlasticSwitchToPartialWorkspaceWorker::GetName() const
```

AST · строки 1101–1104

```
1103 Возвращает "SwitchToPartialWorkspace"
```

<a id="sym-153572"></a>

## FPlasticSwitchToPartialWorkspaceWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1106 · function

```
bool FPlasticSwitchToPartialWorkspaceWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1106–1126

```
1108 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticSwitchToPartialWorkspaceWorker::Execute)
1110 Вызывает check(InCommand.Operation->GetName() == GetName())
1113 Объявляет — TArray<FString> Parameters;
1114 Вызывает Parameters.Add(TEXT("update"))
1115 Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("partial"), Parameters, TArray<FString>(), InCommand.InfoMessages, InCommand.ErrorMessages)
1120 Объявляет — TArray<FString> ProjectFiles;
1121 Вызывает ProjectFiles.Add(FPaths::ConvertRelativePathToFull(FPaths::GetProjectFilePath()))
1122 Вызывает PlasticSourceControlUtils::RunUpdateStatus(ProjectFiles, PlasticSourceControlUtils::EStatusSearchType::ControlledOnly, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
1125 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153573"></a>

## FPlasticSwitchToPartialWorkspaceWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1128 · function

```
bool FPlasticSwitchToPartialWorkspaceWorker::UpdateStates()
```

AST · строки 1128–1131

```
1130 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153574"></a>

## FPlasticGetLocksWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1133 · function

```
FName FPlasticGetLocksWorker::GetName() const
```

AST · строки 1133–1136

```
1135 Возвращает "GetLocks"
```

<a id="sym-153575"></a>

## FPlasticGetLocksWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1138 · function

```
bool FPlasticGetLocksWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1138–1157

```
1140 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticGetLocksWorker::Execute)
1142 Вызывает check(InCommand.Operation->GetName() == GetName())
1143 Объявляет — TSharedRef<FPlasticGetLocks, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPlasticGetLocks>(InCommand.Operation);
1147 Объявляет — const bool bForAllDestBranches = true;
1148 Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunListLocks(GetProvider(), bForAllDestBranches, Operation->Locks)
1152 Объявляет — FString RepositoryName, ServerUrl;
1153 Обновляет InCommand.bCommandSuccessful операцией &= с PlasticSourceControlUtils::GetWorkspaceInfo(InCommand.WorkspaceSelector, InCommand.BranchName, RepositoryName, ServerUrl, InCommand.ErrorMessages)
1156 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153576"></a>

## FPlasticGetLocksWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1159 · function

```
bool FPlasticGetLocksWorker::UpdateStates()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1159–1162

```
1161 Возвращает false
```

<a id="sym-153577"></a>

## FPlasticUnlockWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1164 · function

```
FName FPlasticUnlockWorker::GetName() const
```

AST · строки 1164–1167

```
1166 Возвращает "Unlock"
```

<a id="sym-153578"></a>

## FPlasticUnlockWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1169 · function

```
bool FPlasticUnlockWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1169–1206

```
1171 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticUnlockWorker::Execute)
1173 Вызывает check(InCommand.Operation->GetName() == GetName())
1174 Объявляет — TSharedRef<FPlasticUnlock, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPlasticUnlock>(InCommand.Operation);
1176 Записывает в InCommand.bCommandSuccessful значение true
1178 Объявляет — TArray<FString> Branches;
1179 Перебор — for (const FPlasticSourceControlLockRef& Lock : Operation->Locks)
1181   Вызывает Branches.AddUnique(Lock->Branch)
1183 Перебор — for (const FString& Branch : Branches)
1185   Объявляет — TArray<FString> Parameters;
1186   Вызывает Parameters.Add(TEXT("unlock"))
1187   Если (Operation->bRemove)
1188     Вызывает Parameters.Add(TEXT("--remove"))
1190   Вызывает Parameters.Add(FString::Printf(TEXT("--branch=%s"), *Branch))
1191   Перебор — for (const FPlasticSourceControlLockRef& Lock : Operation->Locks)
1193     Если (Lock->Branch == Branch)
1195       Вызывает Parameters.Add(FString::Printf(TEXT("itemid:%d "), Lock->ItemId))
1198   Обновляет InCommand.bCommandSuccessful операцией &= с PlasticSourceControlUtils::RunCommand(TEXT("lock"), Parameters, TArray<FString>(), InCommand.InfoMessages, InCommand.ErrorMessages)
1202 Вызывает PlasticSourceControlUtils::InvalidateLocksCache()
1203 Вызывает PlasticSourceControlUtils::RunUpdateStatus(InCommand.Files, PlasticSourceControlUtils::EStatusSearchType::ControlledOnly, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
1205 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153579"></a>

## FPlasticUnlockWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1208 · function

```
bool FPlasticUnlockWorker::UpdateStates()
```

AST · строки 1208–1214

```
1210 Вызывает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
1213 Возвращает true
```

<a id="sym-153580"></a>

## FPlasticGetBranchesWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1216 · function

```
FName FPlasticGetBranchesWorker::GetName() const
```

AST · строки 1216–1219

```
1218 Возвращает "GetBranches"
```

<a id="sym-153581"></a>

## FPlasticGetBranchesWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1221 · function

```
bool FPlasticGetBranchesWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1221–1238

```
1223 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticGetBranchesWorker::Execute)
1225 Вызывает check(InCommand.Operation->GetName() == GetName())
1226 Объявляет — TSharedRef<FPlasticGetBranches, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPlasticGetBranches>(InCommand.Operation);
1229 Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunGetBranches(Operation->FromDate, Operation->Branches, InCommand.ErrorMessages)
1233 Объявляет — FString RepositoryName, ServerUrl;
1234 Обновляет InCommand.bCommandSuccessful операцией &= с PlasticSourceControlUtils::GetWorkspaceInfo(InCommand.WorkspaceSelector, InCommand.BranchName, RepositoryName, ServerUrl, InCommand.ErrorMessages)
1237 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153582"></a>

## FPlasticGetBranchesWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1240 · function

```
bool FPlasticGetBranchesWorker::UpdateStates()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1240–1243

```
1242 Возвращает false
```

<a id="sym-153583"></a>

## FPlasticSwitchWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1246 · function

```
FName FPlasticSwitchWorker::GetName() const
```

AST · строки 1246–1249

```
1248 Возвращает "Switch"
```

<a id="sym-153584"></a>

## FPlasticSwitchWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1251 · function

```
bool FPlasticSwitchWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1251–1275

```
1253 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticSwitchWorker::Execute)
1255 Вызывает check(InCommand.Operation->GetName() == GetName())
1256 Объявляет — TSharedRef<FPlasticSwitch, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPlasticSwitch>(InCommand.Operation);
1258 Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunSwitch(Operation->BranchName, Operation->ChangesetId, GetProvider().IsPartialWorkspace(), Operation->UpdatedFiles, InCommand.ErrorMessages)
1262 Объявляет — FString RepositoryName, ServerUrl;
1263 Вызывает PlasticSourceControlUtils::GetWorkspaceInfo(InCommand.WorkspaceSelector, InCommand.BranchName, RepositoryName, ServerUrl, InCommand.ErrorMessages)
1264 Вызывает GetProvider().SetWorkspaceSelector(InCommand.WorkspaceSelector, InCommand.BranchName)
1265 Вызывает PlasticSourceControlUtils::InvalidateLocksCache()
1269 Если (InCommand.bCommandSuccessful && Operation->UpdatedFiles.Num())
1271   Вызывает PlasticSourceControlUtils::RunUpdateStatus(Operation->UpdatedFiles, PlasticSourceControlUtils::EStatusSearchType::ControlledOnly, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
1274 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153585"></a>

## FPlasticSwitchWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1277 · function

```
bool FPlasticSwitchWorker::UpdateStates()
```

AST · строки 1277–1280

```
1279 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153586"></a>

## FPlasticMergeBranchWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1283 · function

```
FName FPlasticMergeBranchWorker::GetName() const
```

AST · строки 1283–1286

```
1285 Возвращает "Merge"
```

<a id="sym-153587"></a>

## FPlasticMergeBranchWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1288 · function

```
bool FPlasticMergeBranchWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1288–1305

```
1290 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticMergeBranchWorker::Execute)
1292 Вызывает check(InCommand.Operation->GetName() == GetName())
1293 Объявляет — TSharedRef<FPlasticMergeBranch, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPlasticMergeBranch>(InCommand.Operation);
1295 Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunMergeBranch(Operation->BranchName, Operation->UpdatedFiles, InCommand.ErrorMessages)
1298 Если (Operation->UpdatedFiles.Num())
1300   Вызывает PlasticSourceControlUtils::InvalidateLocksCache()
1301   Вызывает PlasticSourceControlUtils::RunUpdateStatus(Operation->UpdatedFiles, PlasticSourceControlUtils::EStatusSearchType::ControlledOnly, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
1304 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153588"></a>

## FPlasticMergeBranchWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1307 · function

```
bool FPlasticMergeBranchWorker::UpdateStates()
```

AST · строки 1307–1313

```
1310 Вызывает UpdateChangelistState(GetProvider(), FPlasticSourceControlChangelist::DefaultChangelist, States)
1312 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153589"></a>

## FPlasticCreateBranchWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1316 · function

```
FName FPlasticCreateBranchWorker::GetName() const
```

AST · строки 1316–1319

```
1318 Возвращает "CreateBranch"
```

<a id="sym-153590"></a>

## FPlasticCreateBranchWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1321 · function

```
bool FPlasticCreateBranchWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1321–1329

```
1323 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticCreateBranchWorker::Execute)
1325 Вызывает check(InCommand.Operation->GetName() == GetName())
1326 Объявляет — TSharedRef<FPlasticCreateBranch, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPlasticCreateBranch>(InCommand.Operation);
1328 Возвращает PlasticSourceControlUtils::RunCreateBranch(Operation->BranchName, Operation->Comment, InCommand.ErrorMessages)
```

<a id="sym-153591"></a>

## FPlasticCreateBranchWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1331 · function

```
bool FPlasticCreateBranchWorker::UpdateStates()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1331–1334

```
1333 Возвращает false
```

<a id="sym-153592"></a>

## FPlasticRenameBranchWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1337 · function

```
FName FPlasticRenameBranchWorker::GetName() const
```

AST · строки 1337–1340

```
1339 Возвращает "RenameBranch"
```

<a id="sym-153593"></a>

## FPlasticRenameBranchWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1342 · function

```
bool FPlasticRenameBranchWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1342–1350

```
1344 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticRenameBranchWorker::Execute)
1346 Вызывает check(InCommand.Operation->GetName() == GetName())
1347 Объявляет — TSharedRef<FPlasticRenameBranch, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPlasticRenameBranch>(InCommand.Operation);
1349 Возвращает PlasticSourceControlUtils::RunRenameBranch(Operation->OldName, Operation->NewName, InCommand.ErrorMessages)
```

<a id="sym-153594"></a>

## FPlasticRenameBranchWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1352 · function

```
bool FPlasticRenameBranchWorker::UpdateStates()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1352–1355

```
1354 Возвращает false
```

<a id="sym-153595"></a>

## FPlasticDeleteBranchesWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1358 · function

```
FName FPlasticDeleteBranchesWorker::GetName() const
```

AST · строки 1358–1361

```
1360 Возвращает "DeleteBranches"
```

<a id="sym-153596"></a>

## FPlasticDeleteBranchesWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1363 · function

```
bool FPlasticDeleteBranchesWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1363–1371

```
1365 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticDeleteBranchesWorker::Execute)
1367 Вызывает check(InCommand.Operation->GetName() == GetName())
1368 Объявляет — TSharedRef<FPlasticDeleteBranches, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPlasticDeleteBranches>(InCommand.Operation);
1370 Возвращает PlasticSourceControlUtils::RunDeleteBranches(Operation->BranchNames, InCommand.ErrorMessages)
```

<a id="sym-153597"></a>

## FPlasticDeleteBranchesWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1373 · function

```
bool FPlasticDeleteBranchesWorker::UpdateStates()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1373–1376

```
1375 Возвращает false
```

<a id="sym-153598"></a>

## FPlasticGetChangesetsWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1379 · function

```
FName FPlasticGetChangesetsWorker::GetName() const
```

AST · строки 1379–1382

```
1381 Возвращает "GetChangesets"
```

<a id="sym-153599"></a>

## FPlasticGetChangesetsWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1384 · function

```
bool FPlasticGetChangesetsWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1384–1400

```
1386 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticGetChangesetsWorker::Execute)
1388 Вызывает check(InCommand.Operation->GetName() == GetName())
1389 Объявляет — TSharedRef<FPlasticGetChangesets, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPlasticGetChangesets>(InCommand.Operation);
1392 Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunGetChangesets(Operation->FromDate, Operation->Changesets, InCommand.ErrorMessages)
1396 Обновляет InCommand.bCommandSuccessful операцией &= с PlasticSourceControlUtils::GetChangesetNumber(InCommand.ChangesetNumber, InCommand.ErrorMessages)
1399 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153600"></a>

## FPlasticGetChangesetsWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1402 · function

```
bool FPlasticGetChangesetsWorker::UpdateStates()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1402–1405

```
1404 Возвращает false
```

<a id="sym-153601"></a>

## FPlasticGetChangesetFilesWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1409 · function

```
FName FPlasticGetChangesetFilesWorker::GetName() const
```

AST · строки 1409–1412

```
1411 Возвращает "GetChangesetFiles"
```

<a id="sym-153602"></a>

## FPlasticGetChangesetFilesWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1414 · function

```
bool FPlasticGetChangesetFilesWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1414–1435

```
1416 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticGetChangesetFilesWorker::Execute)
1418 Вызывает check(InCommand.Operation->GetName() == GetName())
1419 Объявляет — TSharedRef<FPlasticGetChangesetFiles, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPlasticGetChangesetFiles>(InCommand.Operation);
1421 Если (!Operation->Changeset.IsValid())
1423   Возвращает false
1427 Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunGetChangesetFiles(Operation->Changeset.ToSharedRef(), Operation->Files, InCommand.ErrorMessages)
1431 Обновляет InCommand.bCommandSuccessful операцией &= с PlasticSourceControlUtils::GetChangesetNumber(InCommand.ChangesetNumber, InCommand.ErrorMessages)
1434 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153603"></a>

## FPlasticGetChangesetFilesWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1437 · function

```
bool FPlasticGetChangesetFilesWorker::UpdateStates()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1437–1440

```
1439 Возвращает false
```

<a id="sym-153604"></a>

## FPlasticUpdateStatusWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1443 · function

```
FName FPlasticUpdateStatusWorker::GetName() const
```

AST · строки 1443–1446

```
1445 Возвращает "UpdateStatus"
```

<a id="sym-153605"></a>

## FPlasticUpdateStatusWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1448 · function

```
bool FPlasticUpdateStatusWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1448–1511

```
1450 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticUpdateStatusWorker::Execute)
1452 Вызывает check(InCommand.Operation->GetName() == GetName())
1453 Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FUpdateStatus>(InCommand.Operation);
1456 Вызывает UE_LOGF(LogSourceControl, Log, "status of %d items (ShouldUpdateHistory=%d, ShouldGetOpenedOnly=%d, ShouldUpdateModifiedState=%d)", InCommand.Files.Num(), Operation->ShouldUpdateHistory(), Operation->ShouldGetOpenedOnly(), Operation->ShouldUpdateModifiedState())
1459 Объявляет — const TArray<FString> Files = GetFilesFromCommand(GetProvider(), InCommand);
1461 Если (Files.Num() > 0)
1463   Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunUpdateStatus(Files, PlasticSourceControlUtils::EStatusSearchType::All, Operation->ShouldUpdateHistory(), InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
1465   Вызывает PlasticSourceControlUtils::RemoveRedundantErrors(InCommand, TEXT("is not in a workspace."))
1466   Если (!InCommand.bCommandSuccessful)
1469     Вызывает UE_LOGF(LogSourceControl, Warning, "Error on 'status', execute a 'checkconnection' to test the connection to the server")
1470     Записывает в InCommand.bConnectionDropped значение !PlasticSourceControlUtils::RunCheckConnection(InCommand.WorkspaceSelector, InCommand.BranchName, InCommand.RepositoryName, InCommand.ServerUrl, InCommand.InfoMessages, InCommand.ErrorMessages)
1471     Возвращает false
1474   Если (Operation->ShouldUpdateHistory())
1477     Обновляет InCommand.bCommandSuccessful операцией &= с PlasticSourceControlUtils::RunGetHistory(Operation->ShouldUpdateHistory(), States, InCommand.ErrorMessages)
1479   Иначе
1481     Объявляет — FPlasticSourceControlSettings& PlasticSettings = GetProvider().AccessSettings();
1482     Если (PlasticSettings.GetUpdateStatusOtherBranches() && AreAllFiles(Files))
1486       Обновляет InCommand.bCommandSuccessful операцией &= с PlasticSourceControlUtils::RunGetHistory(Operation->ShouldUpdateHistory(), States, InCommand.ErrorMessages)
1493 Иначе
1493   Если (Operation->ShouldGetOpenedOnly())
1495     Объявляет — TArray<FString> ProjectDirs;
1496     Вызывает ProjectDirs.Add(FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir()))
1497     Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunUpdateStatus(ProjectDirs, PlasticSourceControlUtils::EStatusSearchType::All, Operation->ShouldUpdateHistory(), InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
1499   Иначе
1503     Записывает в InCommand.bCommandSuccessful значение true
1510 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153606"></a>

## FPlasticUpdateStatusWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1513 · function

```
bool FPlasticUpdateStatusWorker::UpdateStates()
```

AST · строки 1513–1547

```
1515 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticUpdateStatusWorker::UpdateStates)
1518 Перебор — for (const FPlasticSourceControlState& NewState : States)
1520   Если (!NewState.IsPendingChanges())
1522     Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> State = GetProvider().GetStateInternal(NewState.GetFilename());
1523     Если (State->Changelist.IsInitialized())
1526       Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> PreviousChangelist = GetProvider().GetStateInternal(State->Changelist);
1527       Вызывает PreviousChangelist->Files.Remove(State)
1529       Вызывает State->Changelist.Reset()
1532   Иначе
1532     Если (NewState.WorkspaceState == EWorkspaceState::Changed)
1534       Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> State = GetProvider().GetStateInternal(NewState.GetFilename());
1535       Если (State->WorkspaceState != EWorkspaceState::Changed)
1538         Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> DefaultChangelist = GetProvider().GetStateInternal(FPlasticSourceControlChangelist::DefaultChangelist);
1539         Вызывает DefaultChangelist->Files.AddUnique(State)
1541         Записывает в State->Changelist значение FPlasticSourceControlChangelist::DefaultChangelist
1546 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153607"></a>

## FPlasticCopyWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1549 · function

```
FName FPlasticCopyWorker::GetName() const
```

AST · строки 1549–1552

```
1551 Возвращает "Copy"
```

<a id="sym-153608"></a>

## FPlasticCopyWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1554 · function

```
bool FPlasticCopyWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1554–1629

```
1556 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticCopyWorker::Execute)
1558 Вызывает check(InCommand.Operation->GetName() == GetName())
1559 Объявляет — TSharedRef<FCopy, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FCopy>(InCommand.Operation);
1561 Если (InCommand.Files.Num() == 1)
1563   Объявляет — const FString& Origin = InCommand.Files[0];
1564   Объявляет — const FString Destination = FPaths::ConvertRelativePathToFull(Operation->GetDestination());
1567   Объявляет — const bool bIsMoveOperation = (Operation->CopyMethod == FCopy::ECopyMethod::Branch);
1568   Если (bIsMoveOperation)
1570     Вызывает UE_LOGF(LogSourceControl, Log, "Moving %ls to %ls...", *Origin, *Destination)
1574     Объявляет — TArray<FString> DestinationFiles;
1575     Вызывает DestinationFiles.Add(Destination)
1576     Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("undochange"), TArray<FString>(), DestinationFiles, InCommand.InfoMessages, InCommand.ErrorMessages)
1579     Если (InCommand.bCommandSuccessful)
1581       Объявляет — TArray<FString> Parameters;
1582       Вызывает Parameters.Add(TEXT("--nomoveondisk"))
1583       Объявляет — TArray<FString> Files;
1584       Вызывает Files.Add(Origin)
1585       Вызывает Files.Add(Destination)
1586       Если (!GetProvider().IsPartialWorkspace())
1588         Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("move"), Parameters, Files, InCommand.InfoMessages, InCommand.ErrorMessages)
1590       Иначе
1592         Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("partial move"), Parameters, Files, InCommand.InfoMessages, InCommand.ErrorMessages)
1596     Если (InCommand.bCommandSuccessful)
1598       Объявляет — TArray<FString> Files;
1599       Вызывает Files.Add(Origin)
1600       Если (!GetProvider().IsPartialWorkspace())
1602         Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("add"), TArray<FString>(), Files, InCommand.InfoMessages, InCommand.ErrorMessages)
1604       Иначе
1606         Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("partial add"), TArray<FString>(), Files, InCommand.InfoMessages, InCommand.ErrorMessages)
1610   Иначе
1613     Записывает в InCommand.bCommandSuccessful значение true
1617   Объявляет — TArray<FString> BothFiles;
1618   Вызывает BothFiles.Add(Origin)
1619   Вызывает BothFiles.Add(Destination)
1620   Вызывает PlasticSourceControlUtils::InvalidateLocksCache()
1621   Вызывает PlasticSourceControlUtils::RunUpdateStatus(BothFiles, PlasticSourceControlUtils::EStatusSearchType::ControlledOnly, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
1623 Иначе
1625   Вызывает UE_LOGF(LogSourceControl, Error, "Copy is working for one file only: %d provided!", InCommand.Files.Num())
1628 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153609"></a>

## FPlasticCopyWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1631 · function

```
bool FPlasticCopyWorker::UpdateStates()
```

AST · строки 1631–1636

```
1633 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticCopyWorker::UpdateStates)
1635 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153610"></a>

## FPlasticSyncWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1638 · function

```
FName FPlasticSyncWorker::GetName() const
```

AST · строки 1638–1641

```
1640 Возвращает "Sync"
```

<a id="sym-153611"></a>

## FPlasticSyncWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1643 · function

```
bool FPlasticSyncWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1643–1672

```
1645 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticSyncWorker::Execute)
1647 Объявляет — TSharedRef<FPlasticSyncAll, ESPMode::ThreadSafe> SyncOperation = StaticCastSharedRef<FPlasticSyncAll>(InCommand.Operation);
1649 Объявляет — TArray<FString> UpdatedFiles;
1650 Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunUpdate(InCommand.Files, GetProvider().IsPartialWorkspace(), SyncOperation->GetRevision(), UpdatedFiles, InCommand.ErrorMessages)
1654 Объявляет — FString RepositoryName, ServerUrl;
1655 Вызывает PlasticSourceControlUtils::GetWorkspaceInfo(InCommand.WorkspaceSelector, InCommand.BranchName, RepositoryName, ServerUrl, InCommand.ErrorMessages)
1656 Вызывает GetProvider().SetWorkspaceSelector(InCommand.WorkspaceSelector, InCommand.BranchName)
1660 Если (InCommand.bCommandSuccessful && UpdatedFiles.Num())
1662   Вызывает PlasticSourceControlUtils::RunUpdateStatus(UpdatedFiles, PlasticSourceControlUtils::EStatusSearchType::ControlledOnly, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
1665 Если ((InCommand.Operation->GetName() == FName("SyncAll")))
1667   Объявляет — TSharedRef<FPlasticSyncAll, ESPMode::ThreadSafe> SyncAllOperation = StaticCastSharedRef<FPlasticSyncAll>(InCommand.Operation);
1668   Записывает в SyncAllOperation->UpdatedFiles значение MoveTemp(UpdatedFiles)
1671 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153612"></a>

## FPlasticSyncWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1674 · function

```
bool FPlasticSyncWorker::UpdateStates()
```

AST · строки 1674–1679

```
1676 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticSyncWorker::UpdateStates)
1678 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153613"></a>

## FPlasticResolveWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1681 · function

```
FName FPlasticResolveWorker::GetName() const
```

AST · строки 1681–1684

```
1683 Возвращает "Resolve"
```

<a id="sym-153614"></a>

## FPlasticResolveWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1686 · function

```
bool FPlasticResolveWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1686–1719

```
1688 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticResolveWorker::Execute)
1690 Вызывает check(InCommand.Operation->GetName() == GetName())
1693 Перебор — for (const FString& File : InCommand.Files)
1695   Объявляет — auto State = GetProvider().GetStateInternal(File);
1702   Объявляет — TArray<FString> Parameters = State->PendingMergeParameters;
1703   Вызывает Parameters.Add(TEXT("--merge"))
1704   Вызывает Parameters.Add(TEXT("--keepdestination"))
1706   Объявляет — TArray<FString> OneFile;
1707   Вызывает OneFile.Add(State->PendingResolveInfo.BaseFile)
1709   Вызывает UE_LOGF(LogSourceControl, Log, "resolve %ls", *State->PendingResolveInfo.BaseFile)
1711   Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("merge"), Parameters, OneFile, InCommand.InfoMessages, InCommand.ErrorMessages)
1715 Вызывает PlasticSourceControlUtils::InvalidateLocksCache()
1716 Вызывает PlasticSourceControlUtils::RunUpdateStatus(InCommand.Files, PlasticSourceControlUtils::EStatusSearchType::ControlledOnly, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
1718 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153615"></a>

## FPlasticResolveWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1721 · function

```
bool FPlasticResolveWorker::UpdateStates()
```

AST · строки 1721–1726

```
1723 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticResolveWorker::UpdateStates)
1725 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153616"></a>

## FPlasticGetPendingChangelistsWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1729 · function

```
FName FPlasticGetPendingChangelistsWorker::GetName() const
```

AST · строки 1729–1732

```
1731 Возвращает "UpdateChangelistsStatus"
```

<a id="sym-153617"></a>

## FPlasticGetPendingChangelistsWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1734 · function

```
bool FPlasticGetPendingChangelistsWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 1734–1764

```
1736 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticGetPendingChangelistsWorker::Execute)
1738 Вызывает check(InCommand.Operation->GetName() == GetName())
1739 Объявляет — TSharedRef<FUpdatePendingChangelistsStatus, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FUpdatePendingChangelistsStatus>(InCommand.Operation);
1741 Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunGetChangelists(OutChangelistsStates, OutCLFilesStates, InCommand.ErrorMessages)
1742 Если (InCommand.bCommandSuccessful)
1745   Если (!Operation->ShouldUpdateAllChangelists())
1747     Объявляет — const TArray<FSourceControlChangelistRef>& RequestedChangelists = Operation->GetChangelistsToUpdate();
1748     Вызывает OutChangelistsStates.RemoveAll([&RequestedChangelists](const FPlasticSourceControlChangelistState& ChangelistState) { FPlasticSourceControlChangelistRef RemoveChangelistCandidate = StaticCastSharedRef<FPlasticSourceControlChangelist>(ChangelistState.GetChangelist()); return !RequestedChangelists.ContainsByPredicate([&RemoveChangelistCandidate](const FSourceControlChangelistRef& Requested) { return StaticCastSharedRef<FPlasticSourceControlChangelist>(Requested)->GetName() == RemoveChangelistCandidate->GetName(); }); })
1758   Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunGetShelves(OutChangelistsStates, InCommand.ErrorMessages)
1761 Записывает в bCleanupCache значение InCommand.bCommandSuccessful
1763 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153618"></a>

## FPlasticGetPendingChangelistsWorker::Execute::__anone2a4dcce0302

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1749 · function

```
FPlasticGetPendingChangelistsWorker::Execute::__anone2a4dcce0302(const FPlasticSourceControlChangelistState& ChangelistState)
```

Лямбда AST · строки 1749–1755

```
1748 Захват лямбды — [&RequestedChangelists]
1750 Объявляет — FPlasticSourceControlChangelistRef RemoveChangelistCandidate = StaticCastSharedRef<FPlasticSourceControlChangelist>(ChangelistState.GetChangelist());
1751 Возвращает !RequestedChangelists.ContainsByPredicate([&RemoveChangelistCandidate](const FSourceControlChangelistRef& Requested) { return StaticCastSharedRef<FPlasticSourceControlChangelist>(Requested)->GetName() == RemoveChangelistCandidate->GetName(); })
```

<a id="sym-153619"></a>

## FPlasticGetPendingChangelistsWorker::Execute::__anone2a4dcce0302::__anone2a4dcce0402

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1752 · function

```
FPlasticGetPendingChangelistsWorker::Execute::__anone2a4dcce0302::__anone2a4dcce0402(const FSourceControlChangelistRef& Requested)
```

Лямбда AST · строки 1752–1754

```
1751 Захват лямбды — [&RemoveChangelistCandidate]
1753 Возвращает StaticCastSharedRef<FPlasticSourceControlChangelist>(Requested)->GetName() == RemoveChangelistCandidate->GetName()
```

<a id="sym-153620"></a>

## FPlasticGetPendingChangelistsWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1766 · function

```
bool FPlasticGetPendingChangelistsWorker::UpdateStates()
```

AST · строки 1766–1826

```
1768 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticGetPendingChangelistsWorker::UpdateStates)
1770 Объявляет — bool bUpdated = false;
1772 Объявляет — const FDateTime Now = FDateTime::Now();
1775 Цикл — for (int32 StatusIndex = 0; StatusIndex < OutChangelistsStates.Num(); StatusIndex++)
1777   Объявляет — const FPlasticSourceControlChangelistState& CLStatus = OutChangelistsStates[StatusIndex];
1778   Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = GetProvider().GetStateInternal(CLStatus.Changelist);
1780   Записывает в *ChangelistState значение CLStatus
1781   Записывает в ChangelistState->TimeStamp значение Now
1782   Записывает в bUpdated значение true
1785   Объявляет — bool bUpdateFilesStates = (OutCLFilesStates.Num() == OutChangelistsStates.Num());
1786   Если (bUpdateFilesStates)
1788     Вызывает ChangelistState->Files.Reset(OutCLFilesStates[StatusIndex].Num())
1789     Перебор — for (const auto& FileState : OutCLFilesStates[StatusIndex])
1791       Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> CachedFileState = GetProvider().GetStateInternal(FileState.LocalFilename);
1792       Если (CachedFileState->WorkspaceState == EWorkspaceState::Unknown)
1794         Записывает в CachedFileState->WorkspaceState значение FileState.WorkspaceState
1795         Записывает в CachedFileState->TimeStamp значение Now
1797       Записывает в CachedFileState->Changelist значение CLStatus.Changelist
1798       Вызывает ChangelistState->Files.AddUnique(CachedFileState)
1803 Если (bCleanupCache)
1805   Объявляет — TArray<FPlasticSourceControlChangelist> ChangelistsToRemove;
1806   Вызывает GetProvider().GetCachedStateByPredicate([this, &ChangelistsToRemove](const FSourceControlChangelistStateRef& InCLState) { TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> CLState = StaticCastSharedRef<FPlasticSourceControlChangelistState>(InCLState); if (Algo::NoneOf(OutChangelistsStates, [&CLState](const FPlasticSourceControlChangelistState& UpdatedCLState) { return CLState->Changelist == UpdatedCLState.Changelist; })) { ChangelistsToRemove.Add(CLState->Changelist); } return false; })
1819   Перебор — for (const FPlasticSourceControlChangelist& ChangelistToRemove : ChangelistsToRemove)
1821     Вызывает GetProvider().RemoveChangelistFromCache(ChangelistToRemove)
1825 Возвращает bUpdated
```

<a id="sym-153621"></a>

## FPlasticGetPendingChangelistsWorker::UpdateStates::__anone2a4dcce0502

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1806 · function

```
FPlasticGetPendingChangelistsWorker::UpdateStates::__anone2a4dcce0502(const FSourceControlChangelistStateRef& InCLState)
```

Лямбда AST · строки 1806–1817

```
1806 Захват лямбды — [this, &ChangelistsToRemove]
1807 Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> CLState = StaticCastSharedRef<FPlasticSourceControlChangelistState>(InCLState);
1809 Если (Algo::NoneOf(OutChangelistsStates, [&CLState](const FPlasticSourceControlChangelistState& UpdatedCLState) { return CLState->Changelist == UpdatedCLState.Changelist; }))
1813   Вызывает ChangelistsToRemove.Add(CLState->Changelist)
1816 Возвращает false
```

<a id="sym-153622"></a>

## FPlasticGetPendingChangelistsWorker::UpdateStates::__anone2a4dcce0502::__anone2a4dcce0602

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1809 · function

```
FPlasticGetPendingChangelistsWorker::UpdateStates::__anone2a4dcce0502::__anone2a4dcce0602(const FPlasticSourceControlChangelistState& UpdatedCLState)
```

Лямбда AST · строки 1809–1811

```
1809 Захват лямбды — [&CLState]
1810 Возвращает CLState->Changelist == UpdatedCLState.Changelist
```

<a id="sym-153623"></a>

## GenerateUniqueChangelistName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1828 · function

```
FPlasticSourceControlChangelist GenerateUniqueChangelistName(FPlasticSourceControlProvider & PlasticSourceControlProvider)
```

AST · строки 1828–1845

```
1830 Объявляет — FPlasticSourceControlChangelist NewChangelist;
1833 Объявляет — int32 ChangelistNumber = PlasticSourceControlProvider.GetChangesetNumber();
1834 Объявляет — bool bNewNumberOk = false;
1835 Тело цикла — do
1837   Операция — ChangelistNumber++
1838   Записывает в NewChangelist значение FPlasticSourceControlChangelist(FString::FromInt(ChangelistNumber))
1839   Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = PlasticSourceControlProvider.GetStateInternal(NewChangelist);
1840   Записывает в bNewNumberOk значение !ChangelistState->Changelist.IsInitialized()
1835 Условие продолжения — (!bNewNumberOk)
1842 Вызывает NewChangelist.SetInitialized()
1844 Возвращает NewChangelist
```

<a id="sym-153624"></a>

## CreatePendingChangelist

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1847 · function

```
FPlasticSourceControlChangelist CreatePendingChangelist(FPlasticSourceControlProvider & PlasticSourceControlProvider,const FString & InDescription,TArray<FString> & InInfoMessages,TArray<FString> & InErrorMessages)
```

AST · строки 1847–1878

```
1849 Объявляет — FPlasticSourceControlChangelist NewChangelist = GenerateUniqueChangelistName(PlasticSourceControlProvider);
1851 Объявляет — bool bCommandSuccessful;
1852 Объявляет — TArray<FString> Parameters;
1853 Если (PlasticSourceControlProvider.GetPlasticScmVersion() < PlasticSourceControlVersions::NewChangelistFileArgs)
1855   Вызывает Parameters.Add(TEXT("add"))
1856   Вызывает Parameters.Add(TEXT("\"") + NewChangelist.GetName() + TEXT("\""))
1857   Вызывает Parameters.Add(TEXT("\"") + InDescription + TEXT("\""))
1858   Вызывает Parameters.Add(TEXT("--persistent"))
1859   Записывает в bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("changelist"), Parameters, TArray<FString>(), InInfoMessages, InErrorMessages)
1861 Иначе
1863   Вызывает Parameters.Add(TEXT("create"))
1864   Объявляет — const FScopedTempFile ChangelistNameFile(NewChangelist.GetName());
1865   Вызывает Parameters.Add(FString::Printf(TEXT("--namefile=\"%s\""), *ChangelistNameFile.GetFilename()))
1866   Объявляет — const FScopedTempFile ChangelistDescriptionFile(InDescription);
1867   Вызывает Parameters.Add(FString::Printf(TEXT("--descriptionfile=\"%s\""), *ChangelistDescriptionFile.GetFilename()))
1868   Вызывает Parameters.Add(TEXT("--persistent"))
1869   Вызывает UE_LOGF(LogSourceControl, Verbose, "CreatePendingChangelist(%ls):\n\"%ls\"", *NewChangelist.GetName(), *InDescription)
1870   Записывает в bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("changelist"), Parameters, TArray<FString>(), InInfoMessages, InErrorMessages)
1872 Если (!bCommandSuccessful)
1874   Вызывает NewChangelist.Reset()
1877 Возвращает NewChangelist
```

<a id="sym-153625"></a>

## EditChangelistDescription

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1880 · function

```
bool EditChangelistDescription(const FPlasticSourceControlProvider & PlasticSourceControlProvider,const FPlasticSourceControlChangelist & InChangelist,const FString & InDescription,TArray<FString> & InInfoMessages,TArray<FString> & InErrorMessages)
```

AST · строки 1880–1901

```
1882 Объявляет — TArray<FString> Parameters;
1883 Вызывает Parameters.Add(TEXT("edit"))
1884 Если (PlasticSourceControlProvider.GetPlasticScmVersion() < PlasticSourceControlVersions::NewChangelistFileArgs)
1886   Вызывает Parameters.Add(TEXT("\"") + InChangelist.GetName() + TEXT("\""))
1887   Вызывает Parameters.Add(TEXT("description"))
1888   Вызывает Parameters.Add(TEXT("\"") + InDescription + TEXT("\""))
1889   Возвращает PlasticSourceControlUtils::RunCommand(TEXT("changelist"), Parameters, TArray<FString>(), InInfoMessages, InErrorMessages)
1891 Иначе
1893   Объявляет — const FScopedTempFile ChangelistNameFile(InChangelist.GetName());
1894   Вызывает Parameters.Add(FString::Printf(TEXT("--namefile=\"%s\""), *ChangelistNameFile.GetFilename()))
1895   Вызывает Parameters.Add(TEXT("description"))
1896   Объявляет — const FScopedTempFile ChangelistDescriptionFile(InDescription);
1897   Вызывает Parameters.Add(FString::Printf(TEXT("--descriptionfile=\"%s\""), *ChangelistDescriptionFile.GetFilename()))
1898   Вызывает UE_LOGF(LogSourceControl, Verbose, "EditChangelistDescription(%ls\n%ls)", *InChangelist.GetName(), *InDescription)
1899   Возвращает PlasticSourceControlUtils::RunCommand(TEXT("changelist"), Parameters, TArray<FString>(), InInfoMessages, InErrorMessages)
```

<a id="sym-153626"></a>

## MoveFilesToChangelist

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1903 · function

```
bool MoveFilesToChangelist(const FPlasticSourceControlProvider & InSourceControlProvider,const FPlasticSourceControlChangelist & InChangelist,const TArray<FString> & InFiles,TArray<FString> & OutResults,TArray<FString> & OutErrorMessages)
```

AST · строки 1903–1924

```
1905 Если (InFiles.Num() > 0)
1907   Объявляет — TArray<FString> Parameters;
1908   Если (InSourceControlProvider.GetPlasticScmVersion() < PlasticSourceControlVersions::NewChangelistFileArgs)
1910     Вызывает Parameters.Add(TEXT("\"") + InChangelist.GetName() + TEXT("\""))
1911     Вызывает Parameters.Add(TEXT("add"))
1912     Возвращает PlasticSourceControlUtils::RunCommand(TEXT("changelist"), Parameters, InFiles, OutResults, OutErrorMessages)
1914   Иначе
1916     Объявляет — const FScopedTempFile ChangelistNameFile(InChangelist.GetName());
1917     Вызывает Parameters.Add(FString::Printf(TEXT("--namefile=\"%s\""), *ChangelistNameFile.GetFilename()))
1918     Вызывает Parameters.Add(TEXT("add"))
1919     Вызывает UE_LOGF(LogSourceControl, Verbose, "MoveFilesToChangelist: %ls", *InChangelist.GetName())
1920     Возвращает PlasticSourceControlUtils::RunCommand(TEXT("changelist"), Parameters, InFiles, OutResults, OutErrorMessages)
1923 Возвращает true
```

<a id="sym-153627"></a>

## CleanupChangelistDescription

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1927 · function

```
FString CleanupChangelistDescription(const FPlasticSourceControlProvider & InSourceControlProvider,const FText & InDescription)
```

AST · строки 1927–1939

```
1929 Объявляет — FString Description = InDescription.ToString();
1930 Если (InSourceControlProvider.GetPlasticScmVersion() < PlasticSourceControlVersions::NewChangelistFileArgs)
1932   Вызывает Description.ReplaceInline(TEXT("\r\n"), TEXT(" "), ESearchCase::CaseSensitive)
1933   Вызывает Description.ReplaceCharInline(TEXT('\n'), TEXT(' '), ESearchCase::CaseSensitive)
1934   Вызывает Description.ReplaceCharInline(TEXT('\"'), TEXT('\''), ESearchCase::CaseSensitive)
1935   Вызывает Description.ReplaceCharInline(TEXT('?'), TEXT('.'), ESearchCase::CaseSensitive)
1936   Вызывает Description.ReplaceCharInline(TEXT('*'), TEXT('.'), ESearchCase::CaseSensitive)
1938 Возвращает Description
```

<a id="sym-153628"></a>

## FPlasticNewChangelistWorker::FPlasticNewChangelistWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1941 · function

```
FPlasticNewChangelistWorker::FPlasticNewChangelistWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 1941–1945

```
1942 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider) , NewChangelistState(NewChangelist)
1944 Пустое тело функции.
```

<a id="sym-153629"></a>

## FPlasticNewChangelistWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1947 · function

```
FName FPlasticNewChangelistWorker::GetName() const
```

AST · строки 1947–1950

```
1949 Возвращает "NewChangelist"
```

<a id="sym-153630"></a>

## FPlasticNewChangelistWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1952 · function

```
bool FPlasticNewChangelistWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

AST · строки 1952–1993

```
1954 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticNewChangelistWorker::Execute)
1956 Вызывает check(InCommand.Operation->GetName() == GetName())
1957 Объявляет — TSharedRef<FNewChangelist, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FNewChangelist>(InCommand.Operation);
1958 Объявляет — FString Description = CleanupChangelistDescription(GetProvider(), Operation->GetDescription());
1961 Записывает в NewChangelist значение CreatePendingChangelist(GetProvider(), Description, InCommand.InfoMessages, InCommand.ErrorMessages)
1964 Если (NewChangelist.IsInitialized())
1966   Записывает в InCommand.bCommandSuccessful значение true
1968   Записывает в NewChangelistState.Changelist значение NewChangelist
1969   Записывает в NewChangelistState.Description значение MoveTemp(Description)
1971   Вызывает Operation->SetNewChangelist(MakeShared<FPlasticSourceControlChangelist>(NewChangelist))
1973   Если (InCommand.Files.Num() > 0)
1976     Объявляет — TArray<FString> FilesToMove = GetFilesCheckedOut(GetProvider(), InCommand.Files);
1977     Если (FilesToMove.Num() == 0)
1979       Вызывает UE_LOGF(LogSourceControl, Error, "No file can be moved.")
1980       Записывает в InCommand.bCommandSuccessful значение false
1981       Возвращает InCommand.bCommandSuccessful
1984     Записывает в InCommand.bCommandSuccessful значение MoveFilesToChangelist(GetProvider(), NewChangelist, FilesToMove, InCommand.InfoMessages, InCommand.ErrorMessages)
1985     Если (InCommand.bCommandSuccessful)
1987       Записывает в MovedFiles значение MoveTemp(FilesToMove)
1992 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153631"></a>

## FPlasticNewChangelistWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 1995 · function

```
bool FPlasticNewChangelistWorker::UpdateStates()
```

AST · строки 1995–2030

```
1997 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticNewChangelistWorker::UpdateStates)
1999 Если (NewChangelist.IsInitialized())
2001   Объявляет — const FDateTime Now = FDateTime::Now();
2003   Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = GetProvider().GetStateInternal(NewChangelist);
2004   Записывает в *ChangelistState значение NewChangelistState
2005   Записывает в ChangelistState->TimeStamp значение Now
2008   Перебор — for (const FString& MovedFile : MovedFiles)
2010     Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> FileState = GetProvider().GetStateInternal(MovedFile);
2013     Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> PreviousChangelist = GetProvider().GetStateInternal(FileState->Changelist);
2014     Вызывает PreviousChangelist->Files.Remove(FileState)
2017     Вызывает ChangelistState->Files.Add(FileState)
2020     Записывает в FileState->Changelist значение NewChangelist
2021     Записывает в FileState->TimeStamp значение Now
2024   Возвращает true
2026 Иначе
2028   Возвращает false
```

<a id="sym-153632"></a>

## FPlasticDeleteChangelistWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2033 · function

```
FName FPlasticDeleteChangelistWorker::GetName() const
```

AST · строки 2033–2036

```
2035 Возвращает "DeleteChangelist"
```

<a id="sym-153633"></a>

## FPlasticDeleteChangelistWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2038 · function

```
bool FPlasticDeleteChangelistWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

AST · строки 2038–2070

```
2040 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticDeleteChangelistWorker::Execute)
2043 Если (InCommand.Changelist.IsDefault())
2045   Записывает в InCommand.bCommandSuccessful значение false
2047 Иначе
2049   Вызывает check(InCommand.Operation->GetName() == GetName())
2050   Объявляет — TSharedRef<FDeleteChangelist, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FDeleteChangelist>(InCommand.Operation);
2052   Записывает в InCommand.bCommandSuccessful значение DeleteChangelist(GetProvider(), InCommand.Changelist, InCommand.InfoMessages, InCommand.ErrorMessages)
2055   Если (InCommand.Files.Num() > 0 && InCommand.bCommandSuccessful)
2057     Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = GetProvider().GetStateInternal(InCommand.Changelist);
2058     Объявляет — const TArray<FString> Files = FileNamesFromFileStates(ChangelistState->Files);
2059     Записывает в InCommand.bCommandSuccessful значение MoveFilesToChangelist(GetProvider(), FPlasticSourceControlChangelist::DefaultChangelist, Files, InCommand.InfoMessages, InCommand.ErrorMessages)
2063   Если (InCommand.bCommandSuccessful)
2065     Записывает в DeletedChangelist значение InCommand.Changelist
2069 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153634"></a>

## FPlasticDeleteChangelistWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2072 · function

```
bool FPlasticDeleteChangelistWorker::UpdateStates()
```

AST · строки 2072–2082

```
2074 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticDeleteChangelistWorker::UpdateStates)
2076 Если (DeletedChangelist.IsInitialized())
2078   Возвращает GetProvider().RemoveChangelistFromCache(DeletedChangelist)
2081 Возвращает false
```

<a id="sym-153635"></a>

## FPlasticEditChangelistWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2085 · function

```
FName FPlasticEditChangelistWorker::GetName() const
```

AST · строки 2085–2088

```
2087 Возвращает "EditChangelist"
```

<a id="sym-153636"></a>

## FPlasticEditChangelistWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2090 · function

```
bool FPlasticEditChangelistWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

AST · строки 2090–2133

```
2092 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticEditChangelistWorker::Execute)
2094 Вызывает check(InCommand.Operation->GetName() == GetName())
2095 Объявляет — TSharedRef<FEditChangelist, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FEditChangelist>(InCommand.Operation);
2097 Записывает в EditedDescription значение CleanupChangelistDescription(GetProvider(), Operation->GetDescription())
2099 Если (InCommand.Changelist.IsDefault())
2102   Записывает в EditedChangelist значение CreatePendingChangelist(GetProvider(), EditedDescription, InCommand.InfoMessages, InCommand.ErrorMessages)
2103   Если (EditedChangelist.IsInitialized())
2106     Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = GetProvider().GetStateInternal(InCommand.Changelist);
2108     Объявляет — TArray<FString> FilesToMove = GetFilesCheckedOut(GetProvider(), FileNamesFromFileStates(ChangelistState->Files));
2109     Если (FilesToMove.Num() == 0)
2111       Вызывает UE_LOGF(LogSourceControl, Error, "No file can be moved.")
2112       Записывает в InCommand.bCommandSuccessful значение false
2113       Возвращает InCommand.bCommandSuccessful
2116     Записывает в InCommand.bCommandSuccessful значение MoveFilesToChangelist(GetProvider(), EditedChangelist, FilesToMove, InCommand.InfoMessages, InCommand.ErrorMessages)
2117     Если (InCommand.bCommandSuccessful)
2119       Записывает в ReopenedFiles значение MoveTemp(FilesToMove)
2123 Иначе
2125   Записывает в InCommand.bCommandSuccessful значение EditChangelistDescription(GetProvider(), InCommand.Changelist, EditedDescription, InCommand.InfoMessages, InCommand.ErrorMessages)
2126   Если (InCommand.bCommandSuccessful)
2128     Записывает в EditedChangelist значение InCommand.Changelist
2132 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153637"></a>

## FPlasticEditChangelistWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2135 · function

```
bool FPlasticEditChangelistWorker::UpdateStates()
```

AST · строки 2135–2170

```
2137 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticEditChangelistWorker::UpdateStates)
2139 Если (EditedChangelist.IsInitialized())
2141   Объявляет — const FDateTime Now = FDateTime::Now();
2142   Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> EditedChangelistState = GetProvider().GetStateInternal(EditedChangelist);
2143   Записывает в EditedChangelistState->Description значение EditedDescription
2144   Записывает в EditedChangelistState->Changelist значение EditedChangelist
2145   Записывает в EditedChangelistState->TimeStamp значение Now
2148   Перебор — for (const FString& ReopenedFile : ReopenedFiles)
2150     Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> FileState = GetProvider().GetStateInternal(ReopenedFile);
2153     Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> PreviousChangelist = GetProvider().GetStateInternal(FileState->Changelist);
2154     Вызывает PreviousChangelist->Files.Remove(FileState)
2157     Вызывает EditedChangelistState->Files.Add(FileState)
2160     Записывает в FileState->Changelist значение EditedChangelist
2161     Записывает в FileState->TimeStamp значение Now
2164   Возвращает true
2166 Иначе
2168   Возвращает false
```

<a id="sym-153638"></a>

## FPlasticReopenWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2173 · function

```
FName FPlasticReopenWorker::GetName() const
```

AST · строки 2173–2176

```
2175 Возвращает "MoveToChangelist"
```

<a id="sym-153639"></a>

## FPlasticReopenWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2178 · function

```
bool FPlasticReopenWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 2178–2201

```
2180 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticReopenWorker::Execute)
2182 Вызывает check(InCommand.Operation->GetName() == GetName())
2185 Объявляет — TArray<FString> FilesToMove = GetFilesCheckedOut(GetProvider(), InCommand.Files);
2186 Если (FilesToMove.Num() == 0)
2188   Вызывает UE_LOGF(LogSourceControl, Error, "No file can be moved.")
2189   Записывает в InCommand.bCommandSuccessful значение false
2190   Возвращает InCommand.bCommandSuccessful
2193 Записывает в InCommand.bCommandSuccessful значение MoveFilesToChangelist(GetProvider(), InCommand.Changelist, FilesToMove, InCommand.InfoMessages, InCommand.ErrorMessages)
2194 Если (InCommand.bCommandSuccessful)
2196   Записывает в ReopenedFiles значение MoveTemp(FilesToMove)
2197   Записывает в DestinationChangelist значение InCommand.Changelist
2200 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153640"></a>

## FPlasticReopenWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2203 · function

```
bool FPlasticReopenWorker::UpdateStates()
```

AST · строки 2203–2235

```
2205 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticReopenWorker::UpdateStates)
2207 Если (DestinationChangelist.IsInitialized())
2209   Объявляет — const FDateTime Now = FDateTime::Now();
2210   Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> DestinationChangelistState = GetProvider().GetStateInternal(DestinationChangelist);
2213   Перебор — for (const FString& ReopenedFile : ReopenedFiles)
2215     Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> FileState = GetProvider().GetStateInternal(ReopenedFile);
2218     Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> PreviousChangelist = GetProvider().GetStateInternal(FileState->Changelist);
2219     Вызывает PreviousChangelist->Files.Remove(FileState)
2222     Вызывает DestinationChangelistState->Files.Add(FileState)
2225     Записывает в FileState->Changelist значение DestinationChangelist
2226     Записывает в FileState->TimeStamp значение Now
2229   Возвращает ReopenedFiles.Num() > 0
2231 Иначе
2233   Возвращает false
```

<a id="sym-153641"></a>

## CreateShelve

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2237 · function

```
bool CreateShelve(const FString & InChangelistName,const FString & InChangelistDescription,const TArray<FString> & InFilesToShelve,int32 & OutShelveId,TArray<FString> & OutErrorMessages)
```

AST · строки 2237–2264

```
2239 Объявляет — TArray<FString> Results;
2240 Объявляет — TArray<FString> Parameters;
2241 Объявляет — const FString ShelveDescription = FString::Printf(TEXT("Changelist%s: %s"), *InChangelistName, *InChangelistDescription);
2242 Объявляет — const FScopedTempFile CommentsFile(ShelveDescription);
2243 Вызывает Parameters.Add(TEXT("create"))
2244 Вызывает Parameters.Add(FString::Printf(TEXT("-commentsfile=\"%s\""), *CommentsFile.GetFilename()))
2245 Объявляет — const bool bCommandSuccessful = PlasticSourceControlUtils::RunCommand(TEXT("shelveset"), Parameters, InFilesToShelve, Results, OutErrorMessages);
2246 Если (bCommandSuccessful && Results.Num() > 0)
2250   Объявляет — FString CreatedShelveStatus = Results[Results.Num() - 1];
2251   Если (CreatedShelveStatus.StartsWith(TEXT("Created shelve sh:")))
2253     Вызывает CreatedShelveStatus.RightChopInline(18)
2254     Объявляет — int32 SeparatorIndex;
2255     Если (CreatedShelveStatus.FindChar(TEXT('@'), SeparatorIndex))
2257       Вызывает CreatedShelveStatus.LeftInline(SeparatorIndex)
2258       Записывает в OutShelveId значение FCString::Atoi(*CreatedShelveStatus)
2263 Возвращает OutShelveId != ISourceControlState::INVALID_REVISION
```

<a id="sym-153642"></a>

## DeleteShelve

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2266 · function

```
bool DeleteShelve(const int32 InShelveId,TArray<FString> & OutErrorMessages)
```

AST · строки 2266–2273

```
2268 Объявляет — TArray<FString> Results;
2269 Объявляет — TArray<FString> Parameters;
2270 Вызывает Parameters.Add(TEXT("delete"))
2271 Вызывает Parameters.Add(FString::Printf(TEXT("sh:%d"), InShelveId))
2272 Возвращает PlasticSourceControlUtils::RunCommand(TEXT("shelveset"), Parameters, TArray<FString>(), Results, OutErrorMessages)
```

<a id="sym-153643"></a>

## FPlasticShelveWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2275 · function

```
FName FPlasticShelveWorker::GetName() const
```

AST · строки 2275–2278

```
2277 Возвращает "Shelve"
```

<a id="sym-153644"></a>

## FPlasticShelveWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2280 · function

```
bool FPlasticShelveWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 2280–2410

```
2282 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticShelveWorker::Execute)
2284 Вызывает check(InCommand.Operation->GetName() == GetName())
2285 Объявляет — TSharedRef<FShelve, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FShelve>(InCommand.Operation);
2287 Объявляет — FPlasticSourceControlChangelist Changelist(InCommand.Changelist);
2289 Объявляет — TArray<FString> FilesToShelve = InCommand.Files;
2291 Объявляет — int32 PreviousShelveId = ISourceControlState::INVALID_REVISION;
2293 Записывает в InCommand.bCommandSuccessful значение true
2295 Если (InCommand.Changelist.IsInitialized())
2297   Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = GetProvider().GetStateInternal(InCommand.Changelist);
2299   Записывает в PreviousShelveId значение ChangelistState->ShelveId
2302   Если (FilesToShelve.Num() == 0)
2304     Записывает в FilesToShelve значение FileNamesFromFileStates(ChangelistState->Files)
2310   Иначе
2310     Если (ChangelistState->ShelvedFiles.Num() > 0)
2312       Перебор — for (const FSourceControlStateRef& ShelveFile : ChangelistState->ShelvedFiles)
2314         Вызывает FilesToShelve.AddUnique(ShelveFile->GetFilename())
2320   Перебор — for (FString& FileToShelve : FilesToShelve)
2322     Если (!ChangelistState->Files.ContainsByPredicate([&FileToShelve](const FSourceControlStateRef& FileState) { return FileToShelve == FileState->GetFilename(); }))
2324       Вызывает FPaths::MakePathRelativeTo(FileToShelve, *FPaths::ProjectDir())
2325       Вызывает UE_LOGF(LogSourceControl, Error, "The file /%ls is not in the changelist anymore, so the shelve cannot be updated. Unshelve the corresponding change and retry.", *FileToShelve)
2326       Записывает в InCommand.bCommandSuccessful значение false
2331 Если (InCommand.bCommandSuccessful)
2335   Если (InCommand.Changelist.IsDefault())
2338     Записывает в Changelist значение CreatePendingChangelist(GetProvider(), Operation->GetDescription().ToString(), InCommand.InfoMessages, InCommand.ErrorMessages)
2339     Если (Changelist.IsInitialized())
2341       Записывает в InCommand.bCommandSuccessful значение MoveFilesToChangelist(GetProvider(), Changelist, FilesToShelve, InCommand.InfoMessages, InCommand.ErrorMessages)
2342       Если (InCommand.bCommandSuccessful)
2344         Записывает в MovedFiles значение FilesToShelve
2350 Если (InCommand.bCommandSuccessful)
2353   Объявляет — int32 i = 0;
2354   Цикл с условием — while (i < FilesToShelve.Num())
2356     Объявляет — FString& FileToShelve = FilesToShelve[i];
2357     Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> FileState = GetProvider().GetStateInternal(FileToShelve);
2358     Если (FileState->IsModified())
2360       Операция — i++
2362     Иначе
2364       Вызывает FPaths::MakePathRelativeTo(FileToShelve, *FPaths::ProjectDir())
2365       Вызывает UE_LOGF(LogSourceControl, Warning, "The file /%ls is unchanged, it cannot be shelved.", *FileToShelve)
2366       Вызывает FilesToShelve.RemoveAt(i)
2370   Записывает в ChangelistDescription значение *Operation->GetDescription().ToString()
2372   Если (FilesToShelve.Num() > 0)
2374     Записывает в InCommand.bCommandSuccessful значение CreateShelve(Changelist.GetName(), ChangelistDescription, FilesToShelve, ShelveId, InCommand.ErrorMessages)
2376   Иначе
2378     Вызывает UE_LOGF(LogSourceControl, Error, "No file to Shelve")
2379     Записывает в InCommand.bCommandSuccessful значение false
2381   Если (InCommand.bCommandSuccessful)
2383     Записывает в InChangelistToUpdate значение InCommand.Changelist
2384     Записывает в OutChangelistToUpdate значение Changelist
2385     Записывает в ShelvedFiles значение FilesToShelve
2388     Если (PreviousShelveId != ISourceControlState::INVALID_REVISION)
2390       Вызывает DeleteShelve(PreviousShelveId, InCommand.ErrorMessages)
2393   Иначе
2396     Если (Changelist != InCommand.Changelist)
2398       Если (MovedFiles.Num() > 0)
2400         Вызывает MoveFilesToChangelist(GetProvider(), InCommand.Changelist, MovedFiles, InCommand.InfoMessages, InCommand.ErrorMessages)
2403       Вызывает DeleteChangelist(GetProvider(), Changelist, InCommand.InfoMessages, InCommand.ErrorMessages)
2404       Вызывает GetProvider().RemoveChangelistFromCache(Changelist)
2409 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153645"></a>

## FPlasticShelveWorker::Execute::__anone2a4dcce0702

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2322 · function

```
FPlasticShelveWorker::Execute::__anone2a4dcce0702(const FSourceControlStateRef& FileState)
```

Лямбда AST · строки 2322–2322

```
2322 Захват лямбды — [&FileToShelve]
2322 Возвращает FileToShelve == FileState->GetFilename()
```

<a id="sym-153646"></a>

## FPlasticShelveWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2412 · function

```
bool FPlasticShelveWorker::UpdateStates()
```

AST · строки 2412–2461

```
2414 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticShelveWorker::UpdateStates)
2416 Если (OutChangelistToUpdate.IsInitialized())
2418   Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> DestinationChangelistState = GetProvider().GetStateInternal(OutChangelistToUpdate);
2420   Объявляет — bool bMovedFiles = false;
2423   Если (InChangelistToUpdate != OutChangelistToUpdate && MovedFiles.Num() > 0)
2425     Объявляет — const FDateTime Now = FDateTime::Now();
2426     Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> SourceChangelistState = GetProvider().GetStateInternal(InChangelistToUpdate);
2428     Записывает в DestinationChangelistState->Changelist значение OutChangelistToUpdate
2429     Записывает в DestinationChangelistState->Description значение ChangelistDescription
2431     Перебор — for (const FString& MovedFile : MovedFiles)
2433       Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> FileState = GetProvider().GetStateInternal(MovedFile);
2435       Вызывает SourceChangelistState->Files.Remove(FileState)
2436       Вызывает DestinationChangelistState->Files.Add(FileState)
2437       Записывает в FileState->Changelist значение OutChangelistToUpdate
2438       Записывает в FileState->TimeStamp значение Now
2441     Записывает в bMovedFiles значение true
2444   Записывает в DestinationChangelistState->ShelveId значение ShelveId
2445   Записывает в DestinationChangelistState->ShelveDate значение FDateTime::Now()
2448   Вызывает DestinationChangelistState->ShelvedFiles.Reset(ShelvedFiles.Num())
2449   Перебор — for (FString ShelvedFile : ShelvedFiles)
2451     Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> FileState = GetProvider().GetStateInternal(ShelvedFile);
2452     Вызывает PlasticSourceControlUtils::AddShelvedFileToChangelist(DestinationChangelistState.Get(), MoveTemp(ShelvedFile), FileState->WorkspaceState, FString(FileState->MovedFrom))
2455   Возвращает bMovedFiles || ShelvedFiles.Num() > 0
2457 Иначе
2459   Возвращает false
```

<a id="sym-153647"></a>

## FPlasticUnshelveWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2465 · function

```
FName FPlasticUnshelveWorker::GetName() const
```

AST · строки 2465–2468

```
2467 Возвращает "Unshelve"
```

<a id="sym-153648"></a>

## FPlasticUnshelveWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2470 · function

```
bool FPlasticUnshelveWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 2470–2549

```
2472 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticUnshelveWorker::Execute)
2475 Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = GetProvider().GetStateInternal(InCommand.Changelist);
2477 Записывает в InCommand.bCommandSuccessful значение (ChangelistState->ShelveId != ISourceControlState::INVALID_REVISION)
2481 Перебор — for (FString& File : InCommand.Files)
2483   Если (ChangelistState->Files.FindByPredicate([&File](const FSourceControlStateRef& FileState) { return FileState->GetFilename().Equals(File, ESearchCase::IgnoreCase); }))
2485     Вызывает FPaths::MakePathRelativeTo(File, *FPaths::ProjectDir())
2486     Вызывает UE_LOGF(LogSourceControl, Error, "Revert /%ls before unshelving the corresponding change from the shelve.", *File)
2487     Записывает в InCommand.bCommandSuccessful значение false
2491 Если (InCommand.bCommandSuccessful)
2494   Объявляет — TArray<FString> FilesToUnshelve;
2495   Если (InCommand.Files.Num() < ChangelistState->ShelvedFiles.Num())
2497     Если (GetProvider().GetPlasticScmVersion() < PlasticSourceControlVersions::ShelvesetApplySelection)
2500       Вызывает UE_LOGF(LogSourceControl, Error, "Unity Version Control %ls cannot unshelve a selection of files from a shelve. Unshelve them all at once or update to %ls or above.", *GetProvider().GetPlasticScmVersion().String, *PlasticSourceControlVersions::ShelvesetApplySelection.String )
2505       Возвращает false
2507     Объявляет — const FString PathToWorkspaceRoot = GetProvider().GetPathToWorkspaceRoot();
2508     Вызывает FilesToUnshelve.Reset(InCommand.Files.Num())
2509     Перебор — for (FString File : InCommand.Files)
2512       Вызывает FPaths::MakePathRelativeTo(File, *PathToWorkspaceRoot)
2513       Вызывает FilesToUnshelve.Add(TEXT("/") + File)
2518   Вызывает PackageUtils::UnlinkPackagesInMainThread(InCommand.Files)
2522   Объявляет — TArray<FString> Parameters;
2523   Вызывает Parameters.Add(TEXT("apply"))
2524   Вызывает Parameters.Add(FString::Printf(TEXT("sh:%d"), ChangelistState->ShelveId))
2526   Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("shelveset"), Parameters, FilesToUnshelve, InCommand.InfoMessages, InCommand.ErrorMessages)
2530   Вызывает PackageUtils::ReloadPackagesInMainThread(InCommand.Files)
2533 Если (InCommand.bCommandSuccessful)
2536   Записывает в InCommand.bCommandSuccessful значение MoveFilesToChangelist(GetProvider(), InCommand.Changelist, InCommand.Files, InCommand.InfoMessages, InCommand.ErrorMessages)
2539 Если (InCommand.bCommandSuccessful)
2542   Вызывает PlasticSourceControlUtils::InvalidateLocksCache()
2543   Вызывает PlasticSourceControlUtils::RunUpdateStatus(InCommand.Files, PlasticSourceControlUtils::EStatusSearchType::ControlledOnly, false, InCommand.ErrorMessages, States, InCommand.ChangesetNumber)
2545   Записывает в ChangelistToUpdate значение InCommand.Changelist
2548 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153649"></a>

## FPlasticUnshelveWorker::Execute::__anone2a4dcce0802

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2483 · function

```
FPlasticUnshelveWorker::Execute::__anone2a4dcce0802(const FSourceControlStateRef& FileState)
```

Лямбда AST · строки 2483–2483

```
2483 Захват лямбды — [&File]
2483 Возвращает FileState->GetFilename().Equals(File, ESearchCase::IgnoreCase)
```

<a id="sym-153650"></a>

## FPlasticUnshelveWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2551 · function

```
bool FPlasticUnshelveWorker::UpdateStates()
```

AST · строки 2551–2558

```
2553 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticUnshelveWorker::UpdateStates)
2555 Вызывает UpdateChangelistState(GetProvider(), ChangelistToUpdate, States)
2557 Возвращает PlasticSourceControlUtils::UpdateCachedStates(MoveTemp(States))
```

<a id="sym-153651"></a>

## FPlasticDeleteShelveWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2560 · function

```
FName FPlasticDeleteShelveWorker::GetName() const
```

AST · строки 2560–2563

```
2562 Возвращает "DeleteShelved"
```

<a id="sym-153652"></a>

## FPlasticDeleteShelveWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2565 · function

```
bool FPlasticDeleteShelveWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 2565–2617

```
2567 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticDeleteShelveWorker::Execute)
2569 Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = GetProvider().GetStateInternal(InCommand.Changelist);
2571 Записывает в InCommand.bCommandSuccessful значение (ChangelistState->ShelveId != ISourceControlState::INVALID_REVISION)
2574 Объявляет — TArray<FString> FilesToShelve;
2575 Если (InCommand.Files.Num() < ChangelistState->ShelvedFiles.Num())
2577   Перебор — for (const auto& ShelveState : ChangelistState->ShelvedFiles)
2579     Если (!InCommand.Files.Contains(ShelveState->GetFilename()))
2581       Объявляет — FString File = ShelveState->GetFilename();
2584       Если (ChangelistState->Files.ContainsByPredicate([&File](FSourceControlStateRef& State) { return File == State->GetFilename(); }))
2586         Вызывает FilesToShelve.Add(MoveTemp(File))
2588       Иначе
2590         Вызывает FPaths::MakePathRelativeTo(File, *FPaths::ProjectDir())
2591         Вызывает UE_LOGF(LogSourceControl, Error, "The file /%ls is not in the changelist anymore, so the shelve cannot be updated. Unshelve the corresponding change and retry.", *File)
2592         Записывает в InCommand.bCommandSuccessful значение false
2598 Если (InCommand.bCommandSuccessful)
2600   Записывает в ChangelistToUpdate значение InCommand.Changelist
2601   Записывает в FilesToRemove значение InCommand.Files
2604 Если (InCommand.bCommandSuccessful && FilesToShelve.Num() > 0)
2607   Записывает в InCommand.bCommandSuccessful значение CreateShelve(InCommand.Changelist.GetName(), ChangelistState->GetDescriptionText().ToString(), FilesToShelve, ShelveId, InCommand.ErrorMessages)
2610 Если (InCommand.bCommandSuccessful)
2613   Записывает в InCommand.bCommandSuccessful значение DeleteShelve(ChangelistState->ShelveId, InCommand.ErrorMessages)
2616 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153653"></a>

## FPlasticDeleteShelveWorker::Execute::__anone2a4dcce0902

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2584 · function

```
FPlasticDeleteShelveWorker::Execute::__anone2a4dcce0902(FSourceControlStateRef& State)
```

Лямбда AST · строки 2584–2584

```
2584 Захват лямбды — [&File]
2584 Возвращает File == State->GetFilename()
```

<a id="sym-153654"></a>

## FPlasticDeleteShelveWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2619 · function

```
bool FPlasticDeleteShelveWorker::UpdateStates()
```

AST · строки 2619–2650

```
2621 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticDeleteShelveWorker::UpdateStates)
2623 Если (ChangelistToUpdate.IsInitialized())
2625   Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = GetProvider().GetStateInternal(ChangelistToUpdate);
2627   Записывает в ChangelistState->ShelveId значение ShelveId
2629   Если (FilesToRemove.Num() > 0)
2632     Возвращает ChangelistState->ShelvedFiles.RemoveAll([this](FSourceControlStateRef& State) -> bool { return Algo::AnyOf(FilesToRemove, [&State](const FString& File) { return State->GetFilename() == File; }); }) > 0
2639   Иначе
2641     Объявляет — bool bHadShelvedFiles = (ChangelistState->ShelvedFiles.Num() > 0);
2642     Вызывает ChangelistState->ShelvedFiles.Reset()
2643     Возвращает bHadShelvedFiles
2646 Иначе
2648   Возвращает false
```

<a id="sym-153655"></a>

## FPlasticDeleteShelveWorker::UpdateStates::__anone2a4dcce0a02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2633 · function

```
bool FPlasticDeleteShelveWorker::UpdateStates::__anone2a4dcce0a02(FSourceControlStateRef& State)
```

Лямбда AST · строки 2633–2637

```
2632 Захват лямбды — [this]
2634 Возвращает Algo::AnyOf(FilesToRemove, [&State](const FString& File) { return State->GetFilename() == File; })
```

<a id="sym-153656"></a>

## FPlasticDeleteShelveWorker::UpdateStates::__anone2a4dcce0a02::__anone2a4dcce0b02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2634 · function

```
FPlasticDeleteShelveWorker::UpdateStates::__anone2a4dcce0a02::__anone2a4dcce0b02(const FString& File)
```

Лямбда AST · строки 2634–2636

```
2634 Захват лямбды — [&State]
2635 Возвращает State->GetFilename() == File
```

<a id="sym-153657"></a>

## FPlasticGetChangelistDetailsWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2666 · function

```
FName FPlasticGetChangelistDetailsWorker::GetName() const
```

AST · строки 2666–2669

```
2668 Возвращает "GetChangelistDetails"
```

<a id="sym-153658"></a>

## FPlasticGetChangelistDetailsWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2671 · function

```
bool FPlasticGetChangelistDetailsWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 2671–2733

```
2673 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticGetChangelistDetailsWorker::Execute)
2675 Объявляет — TSharedRef<FGetChangelistDetails, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FGetChangelistDetails>(InCommand.Operation);
2678 Объявляет — const FString& ShelveId = Operation->GetChangelistNumber();
2679 Если (ShelveId.IsEmpty())
2681   Записывает в InCommand.bCommandSuccessful значение false
2682   Вызывает InCommand.ErrorMessages.Add((LOCTEXT("GetChangelistDetailsEmptyId", "GetChangelistDetails failed. Shelve Id is empty.").ToString()))
2683   Возвращает false
2686 Объявляет — FString Comment;
2687 Объявляет — FString Owner;
2688 Объявляет — FDateTime Date;
2689 Объявляет — TArray<FPlasticSourceControlRevision> BaseRevisions;
2690 Записывает в InCommand.bCommandSuccessful значение PlasticSourceControlUtils::RunGetShelve(FCString::Atoi(*ShelveId), Comment, Date, Owner, BaseRevisions, InCommand.ErrorMessages)
2691 Если (!InCommand.bCommandSuccessful)
2693   Записывает в InCommand.bCommandSuccessful значение false
2694   Вызывает InCommand.ErrorMessages.Add((LOCTEXT("GetChangelistDetailsInvalidId", "GetChangelistDetails failed. Shelve Id is invalid.").ToString()))
2695   Возвращает false
2698 Вызывает UE_LOGF(LogSourceControl, Log, "GetChangelistDetails: %d files in shelve %ls", BaseRevisions.Num(), *ShelveId)
2700 Объявляет — TMap<FString, FString> Record;
2702 Вызывает Record.Add({ ReviewHelpers::ChangelistStatusKey, ReviewHelpers::ChangelistPendingStatusKey })
2703 Вызывает Record.Add({ ReviewHelpers::AuthorKey, Owner })
2704 Вызывает Record.Add({ ReviewHelpers::DescriptionKey, Comment })
2705 Вызывает Record.Add({ ReviewHelpers::TimeKey, LexToString(Date.ToUnixTimestamp()) })
2707 Объявляет — uint32 RecordFileIndex = 0;
2708 Перебор — for (auto& Revision : BaseRevisions)
2711   Объявляет — FString RecordFileIndexStr = LexToString(RecordFileIndex);
2713   Объявляет — FString RecordFileMapKey = ReviewHelpers::FileDepotKey + RecordFileIndexStr;
2715   Объявляет — FString RecordRevisionMapKey = ReviewHelpers::FileRevisionKey + RecordFileIndexStr;
2717   Объявляет — FString RecordActionMapKey = ReviewHelpers::FileActionKey + RecordFileIndexStr;
2719   Вызывает UE_LOGF(LogSourceControl, Log, "GetChangelistDetails: %ls baserevid:%d %ls", *Revision.Filename, Revision.RevisionId, *Revision.Action)
2721   Вызывает Record.Add({ MoveTemp(RecordFileMapKey), MoveTemp(Revision.Filename) })
2722   Вызывает Record.Add({ MoveTemp(RecordRevisionMapKey), LexToString(Revision.RevisionId) })
2723   Вызывает Record.Add({ MoveTemp(RecordActionMapKey), Revision.Action })
2725   Операция — RecordFileIndex++
2728 Объявляет — TArray<TMap<FString, FString>> ChangelistRecord;
2729 Вызывает ChangelistRecord.Add(MoveTemp(Record))
2730 Вызывает Operation->SetChangelistDetails(MoveTemp(ChangelistRecord))
2732 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153659"></a>

## FPlasticGetChangelistDetailsWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2735 · function

```
bool FPlasticGetChangelistDetailsWorker::UpdateStates()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2735–2738

```
2737 Возвращает false
```

<a id="sym-153660"></a>

## FPlasticGetFileWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2740 · function

```
FName FPlasticGetFileWorker::GetName() const
```

AST · строки 2740–2743

```
2742 Возвращает "GetFile"
```

<a id="sym-153661"></a>

## FPlasticGetFileWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2745 · function

```
bool FPlasticGetFileWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

AST · строки 2745–2773

```
2747 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticGetFileWorker::Execute)
2749 Объявляет — TSharedRef<FGetFile, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FGetFile>(InCommand.Operation);
2751 Объявляет — FPlasticSourceControlRevision SourceControlRevision;
2752 Записывает в SourceControlRevision.Filename значение FPaths::ConvertRelativePathToFull(Operation->GetDepotFilePath())
2754 Если (Operation->IsShelve())
2756   Записывает в SourceControlRevision.ShelveId значение FCString::Atoi(*Operation->GetChangelistNumber())
2757   Вызывает UE_LOGF(LogSourceControl, Log, "GetFile(ShelveId:%d)", SourceControlRevision.ShelveId)
2759 Иначе
2761   Записывает в SourceControlRevision.RevisionId значение FCString::Atoi(*Operation->GetRevisionNumber())
2762   Вызывает UE_LOGF(LogSourceControl, Log, "GetFile(revid:%d)", SourceControlRevision.RevisionId)
2765 Объявляет — FString OutFilename;
2766 Записывает в InCommand.bCommandSuccessful значение SourceControlRevision.Get(OutFilename, InCommand.Concurrency)
2767 Если (InCommand.bCommandSuccessful)
2769   Вызывает Operation->SetOutPackageFilename(OutFilename)
2772 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-153662"></a>

## FPlasticGetFileWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.cpp, строка 2775 · function

```
bool FPlasticGetFileWorker::UpdateStates()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2775–2778

```
2777 Возвращает false
```

<a id="sym-153663"></a>

## FPlasticRevertUnchanged::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 33 · prototype

```
FName FPlasticRevertUnchanged::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153501)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153664"></a>

## FPlasticRevertUnchanged::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 35 · prototype

```
FText FPlasticRevertUnchanged::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153502)

<a id="sym-153665"></a>

## FPlasticSyncAll::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 48 · prototype

```
FName FPlasticSyncAll::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153503)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153666"></a>

## FPlasticSyncAll::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 50 · prototype

```
FText FPlasticSyncAll::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153504)

<a id="sym-153667"></a>

## FPlasticRevertAll::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 64 · prototype

```
FName FPlasticRevertAll::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153505)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153668"></a>

## FPlasticRevertAll::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 66 · prototype

```
FText FPlasticRevertAll::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153506)

<a id="sym-153669"></a>

## FPlasticRevertToRevision::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 80 · prototype

```
FName FPlasticRevertToRevision::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153507)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153670"></a>

## FPlasticRevertToRevision::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 82 · prototype

```
FText FPlasticRevertToRevision::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153508)

<a id="sym-153671"></a>

## FPlasticMakeWorkspace::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 99 · prototype

```
FName FPlasticMakeWorkspace::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153509)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153672"></a>

## FPlasticMakeWorkspace::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 101 · prototype

```
FText FPlasticMakeWorkspace::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153510)

<a id="sym-153673"></a>

## FPlasticSwitchToPartialWorkspace::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 117 · prototype

```
FName FPlasticSwitchToPartialWorkspace::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153511)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153674"></a>

## FPlasticSwitchToPartialWorkspace::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 119 · prototype

```
FText FPlasticSwitchToPartialWorkspace::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153512)

<a id="sym-153675"></a>

## FPlasticGetLocks::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 130 · prototype

```
FName FPlasticGetLocks::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153513)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153676"></a>

## FPlasticGetLocks::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 132 · prototype

```
FText FPlasticGetLocks::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153514)

<a id="sym-153677"></a>

## FPlasticUnlock::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 146 · prototype

```
FName FPlasticUnlock::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153515)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153678"></a>

## FPlasticUnlock::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 148 · prototype

```
FText FPlasticUnlock::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153516)

<a id="sym-153679"></a>

## FPlasticGetBranches::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 165 · prototype

```
FName FPlasticGetBranches::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153517)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153680"></a>

## FPlasticGetBranches::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 167 · prototype

```
FText FPlasticGetBranches::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153518)

<a id="sym-153681"></a>

## FPlasticSwitch::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 184 · prototype

```
FName FPlasticSwitch::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153519)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153682"></a>

## FPlasticSwitch::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 186 · prototype

```
FText FPlasticSwitch::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153520)

<a id="sym-153683"></a>

## FPlasticMergeBranch::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 206 · prototype

```
FName FPlasticMergeBranch::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153521)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153684"></a>

## FPlasticMergeBranch::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 208 · prototype

```
FText FPlasticMergeBranch::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153522)

<a id="sym-153685"></a>

## FPlasticCreateBranch::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 225 · prototype

```
FName FPlasticCreateBranch::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153523)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153686"></a>

## FPlasticCreateBranch::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 227 · prototype

```
FText FPlasticCreateBranch::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153524)

<a id="sym-153687"></a>

## FPlasticRenameBranch::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 241 · prototype

```
FName FPlasticRenameBranch::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153525)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153688"></a>

## FPlasticRenameBranch::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 243 · prototype

```
FText FPlasticRenameBranch::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153526)

<a id="sym-153689"></a>

## FPlasticDeleteBranches::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 257 · prototype

```
FName FPlasticDeleteBranches::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153527)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153690"></a>

## FPlasticDeleteBranches::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 259 · prototype

```
FText FPlasticDeleteBranches::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153528)

<a id="sym-153691"></a>

## FPlasticGetChangesets::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 272 · prototype

```
FName FPlasticGetChangesets::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153529)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153692"></a>

## FPlasticGetChangesets::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 274 · prototype

```
FText FPlasticGetChangesets::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153530)

<a id="sym-153693"></a>

## FPlasticGetChangesetFiles::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 291 · prototype

```
FName FPlasticGetChangesetFiles::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153531)

Комментарий исходника

```
ISourceControlOperation interface
```

<a id="sym-153694"></a>

## FPlasticGetChangesetFiles::GetInProgressString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 293 · prototype

```
FText FPlasticGetChangesetFiles::GetInProgressString() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153532)

<a id="sym-153695"></a>

## FPlasticConnectWorker::FPlasticConnectWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 308 · function

```
FPlasticConnectWorker::FPlasticConnectWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 308–310

```
309 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
310 Пустое тело функции.
```

<a id="sym-153696"></a>

## FPlasticConnectWorker::~FPlasticConnectWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 311 · prototype

```
FPlasticConnectWorker::~FPlasticConnectWorker()
```

Явное объявление · строки 311–311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153697"></a>

## FPlasticConnectWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 313 · prototype

```
FName FPlasticConnectWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153534)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153698"></a>

## FPlasticConnectWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 314 · prototype

```
bool FPlasticConnectWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153535)

<a id="sym-153699"></a>

## FPlasticConnectWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 315 · prototype

```
bool FPlasticConnectWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153536)

<a id="sym-153700"></a>

## FPlasticCheckOutWorker::FPlasticCheckOutWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 325 · function

```
FPlasticCheckOutWorker::FPlasticCheckOutWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 325–328

```
326 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider) , InChangelist(FPlasticSourceControlChangelist::DefaultChangelist)
328 Пустое тело функции.
```

<a id="sym-153701"></a>

## FPlasticCheckOutWorker::~FPlasticCheckOutWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 329 · prototype

```
FPlasticCheckOutWorker::~FPlasticCheckOutWorker()
```

Явное объявление · строки 329–329

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153702"></a>

## FPlasticCheckOutWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 331 · prototype

```
FName FPlasticCheckOutWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153538)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153703"></a>

## FPlasticCheckOutWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 332 · prototype

```
bool FPlasticCheckOutWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153539)

<a id="sym-153704"></a>

## FPlasticCheckOutWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 333 · prototype

```
bool FPlasticCheckOutWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153540)

<a id="sym-153705"></a>

## FPlasticCheckInWorker::FPlasticCheckInWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 347 · function

```
FPlasticCheckInWorker::FPlasticCheckInWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 347–349

```
348 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
349 Пустое тело функции.
```

<a id="sym-153706"></a>

## FPlasticCheckInWorker::~FPlasticCheckInWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 350 · prototype

```
FPlasticCheckInWorker::~FPlasticCheckInWorker()
```

Явное объявление · строки 350–350

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153707"></a>

## FPlasticCheckInWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 352 · prototype

```
FName FPlasticCheckInWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153544)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153708"></a>

## FPlasticCheckInWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 353 · prototype

```
bool FPlasticCheckInWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153545)

<a id="sym-153709"></a>

## FPlasticCheckInWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 354 · prototype

```
bool FPlasticCheckInWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153546)

<a id="sym-153710"></a>

## FPlasticMarkForAddWorker::FPlasticMarkForAddWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 368 · function

```
FPlasticMarkForAddWorker::FPlasticMarkForAddWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 368–371

```
369 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider) , InChangelist(FPlasticSourceControlChangelist::DefaultChangelist)
371 Пустое тело функции.
```

<a id="sym-153711"></a>

## FPlasticMarkForAddWorker::~FPlasticMarkForAddWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 372 · prototype

```
FPlasticMarkForAddWorker::~FPlasticMarkForAddWorker()
```

Явное объявление · строки 372–372

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153712"></a>

## FPlasticMarkForAddWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 374 · prototype

```
FName FPlasticMarkForAddWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153547)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153713"></a>

## FPlasticMarkForAddWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 375 · prototype

```
bool FPlasticMarkForAddWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153548)

<a id="sym-153714"></a>

## FPlasticMarkForAddWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 376 · prototype

```
bool FPlasticMarkForAddWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153549)

<a id="sym-153715"></a>

## FPlasticDeleteWorker::FPlasticDeleteWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 390 · function

```
FPlasticDeleteWorker::FPlasticDeleteWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 390–393

```
391 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider) , InChangelist(FPlasticSourceControlChangelist::DefaultChangelist)
393 Пустое тело функции.
```

<a id="sym-153716"></a>

## FPlasticDeleteWorker::~FPlasticDeleteWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 394 · prototype

```
FPlasticDeleteWorker::~FPlasticDeleteWorker()
```

Явное объявление · строки 394–394

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153717"></a>

## FPlasticDeleteWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 396 · prototype

```
FName FPlasticDeleteWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153550)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153718"></a>

## FPlasticDeleteWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 397 · prototype

```
bool FPlasticDeleteWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153551)

<a id="sym-153719"></a>

## FPlasticDeleteWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 398 · prototype

```
bool FPlasticDeleteWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153552)

<a id="sym-153720"></a>

## FPlasticRevertWorker::FPlasticRevertWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 412 · function

```
FPlasticRevertWorker::FPlasticRevertWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 412–414

```
413 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
414 Пустое тело функции.
```

<a id="sym-153721"></a>

## FPlasticRevertWorker::~FPlasticRevertWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 415 · prototype

```
FPlasticRevertWorker::~FPlasticRevertWorker()
```

Явное объявление · строки 415–415

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153722"></a>

## FPlasticRevertWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 417 · prototype

```
FName FPlasticRevertWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153553)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153723"></a>

## FPlasticRevertWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 418 · prototype

```
bool FPlasticRevertWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153554)

<a id="sym-153724"></a>

## FPlasticRevertWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 419 · prototype

```
bool FPlasticRevertWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153557)

<a id="sym-153725"></a>

## FPlasticRevertUnchangedWorker::FPlasticRevertUnchangedWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 430 · function

```
FPlasticRevertUnchangedWorker::FPlasticRevertUnchangedWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 430–432

```
431 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
432 Пустое тело функции.
```

<a id="sym-153726"></a>

## FPlasticRevertUnchangedWorker::~FPlasticRevertUnchangedWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 433 · prototype

```
FPlasticRevertUnchangedWorker::~FPlasticRevertUnchangedWorker()
```

Явное объявление · строки 433–433

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153727"></a>

## FPlasticRevertUnchangedWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 435 · prototype

```
FName FPlasticRevertUnchangedWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153559)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153728"></a>

## FPlasticRevertUnchangedWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 436 · prototype

```
bool FPlasticRevertUnchangedWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153560)

<a id="sym-153729"></a>

## FPlasticRevertUnchangedWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 437 · prototype

```
bool FPlasticRevertUnchangedWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153561)

<a id="sym-153730"></a>

## FPlasticRevertAllWorker::FPlasticRevertAllWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 448 · function

```
FPlasticRevertAllWorker::FPlasticRevertAllWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 448–450

```
449 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
450 Пустое тело функции.
```

<a id="sym-153731"></a>

## FPlasticRevertAllWorker::~FPlasticRevertAllWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 451 · prototype

```
FPlasticRevertAllWorker::~FPlasticRevertAllWorker()
```

Явное объявление · строки 451–451

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153732"></a>

## FPlasticRevertAllWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 453 · prototype

```
FName FPlasticRevertAllWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153562)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153733"></a>

## FPlasticRevertAllWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 454 · prototype

```
bool FPlasticRevertAllWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153563)

<a id="sym-153734"></a>

## FPlasticRevertAllWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 455 · prototype

```
bool FPlasticRevertAllWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153564)

<a id="sym-153735"></a>

## FPlasticRevertToRevisionWorker::FPlasticRevertToRevisionWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 466 · function

```
FPlasticRevertToRevisionWorker::FPlasticRevertToRevisionWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 466–468

```
467 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
468 Пустое тело функции.
```

<a id="sym-153736"></a>

## FPlasticRevertToRevisionWorker::~FPlasticRevertToRevisionWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 469 · prototype

```
FPlasticRevertToRevisionWorker::~FPlasticRevertToRevisionWorker()
```

Явное объявление · строки 469–469

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153737"></a>

## FPlasticRevertToRevisionWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 471 · prototype

```
FName FPlasticRevertToRevisionWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153565)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153738"></a>

## FPlasticRevertToRevisionWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 472 · prototype

```
bool FPlasticRevertToRevisionWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153566)

<a id="sym-153739"></a>

## FPlasticRevertToRevisionWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 473 · prototype

```
bool FPlasticRevertToRevisionWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153567)

<a id="sym-153740"></a>

## FPlasticMakeWorkspaceWorker::FPlasticMakeWorkspaceWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 484 · function

```
FPlasticMakeWorkspaceWorker::FPlasticMakeWorkspaceWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 484–486

```
485 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
486 Пустое тело функции.
```

<a id="sym-153741"></a>

## FPlasticMakeWorkspaceWorker::~FPlasticMakeWorkspaceWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 487 · prototype

```
FPlasticMakeWorkspaceWorker::~FPlasticMakeWorkspaceWorker()
```

Явное объявление · строки 487–487

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153742"></a>

## FPlasticMakeWorkspaceWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 489 · prototype

```
FName FPlasticMakeWorkspaceWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153568)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153743"></a>

## FPlasticMakeWorkspaceWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 490 · prototype

```
bool FPlasticMakeWorkspaceWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153569)

<a id="sym-153744"></a>

## FPlasticMakeWorkspaceWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 491 · prototype

```
bool FPlasticMakeWorkspaceWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153570)

<a id="sym-153745"></a>

## FPlasticSwitchToPartialWorkspaceWorker::FPlasticSwitchToPartialWorkspaceWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 498 · function

```
FPlasticSwitchToPartialWorkspaceWorker::FPlasticSwitchToPartialWorkspaceWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 498–500

```
499 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
500 Пустое тело функции.
```

<a id="sym-153746"></a>

## FPlasticSwitchToPartialWorkspaceWorker::~FPlasticSwitchToPartialWorkspaceWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 501 · prototype

```
FPlasticSwitchToPartialWorkspaceWorker::~FPlasticSwitchToPartialWorkspaceWorker()
```

Явное объявление · строки 501–501

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153747"></a>

## FPlasticSwitchToPartialWorkspaceWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 503 · prototype

```
FName FPlasticSwitchToPartialWorkspaceWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153571)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153748"></a>

## FPlasticSwitchToPartialWorkspaceWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 504 · prototype

```
bool FPlasticSwitchToPartialWorkspaceWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153572)

<a id="sym-153749"></a>

## FPlasticSwitchToPartialWorkspaceWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 505 · prototype

```
bool FPlasticSwitchToPartialWorkspaceWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153573)

<a id="sym-153750"></a>

## FPlasticGetLocksWorker::FPlasticGetLocksWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 516 · function

```
FPlasticGetLocksWorker::FPlasticGetLocksWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 516–518

```
517 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
518 Пустое тело функции.
```

<a id="sym-153751"></a>

## FPlasticGetLocksWorker::~FPlasticGetLocksWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 519 · prototype

```
FPlasticGetLocksWorker::~FPlasticGetLocksWorker()
```

Явное объявление · строки 519–519

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153752"></a>

## FPlasticGetLocksWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 521 · prototype

```
FName FPlasticGetLocksWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153574)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153753"></a>

## FPlasticGetLocksWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 522 · prototype

```
bool FPlasticGetLocksWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153575)

<a id="sym-153754"></a>

## FPlasticGetLocksWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 523 · prototype

```
bool FPlasticGetLocksWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153576)

<a id="sym-153755"></a>

## FPlasticUnlockWorker::FPlasticUnlockWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 530 · function

```
FPlasticUnlockWorker::FPlasticUnlockWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 530–532

```
531 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
532 Пустое тело функции.
```

<a id="sym-153756"></a>

## FPlasticUnlockWorker::~FPlasticUnlockWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 533 · prototype

```
FPlasticUnlockWorker::~FPlasticUnlockWorker()
```

Явное объявление · строки 533–533

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153757"></a>

## FPlasticUnlockWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 535 · prototype

```
FName FPlasticUnlockWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153577)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153758"></a>

## FPlasticUnlockWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 536 · prototype

```
bool FPlasticUnlockWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153578)

<a id="sym-153759"></a>

## FPlasticUnlockWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 537 · prototype

```
bool FPlasticUnlockWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153579)

<a id="sym-153760"></a>

## FPlasticGetBranchesWorker::FPlasticGetBranchesWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 548 · function

```
FPlasticGetBranchesWorker::FPlasticGetBranchesWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 548–550

```
549 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
550 Пустое тело функции.
```

<a id="sym-153761"></a>

## FPlasticGetBranchesWorker::~FPlasticGetBranchesWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 551 · prototype

```
FPlasticGetBranchesWorker::~FPlasticGetBranchesWorker()
```

Явное объявление · строки 551–551

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153762"></a>

## FPlasticGetBranchesWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 553 · prototype

```
FName FPlasticGetBranchesWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153580)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153763"></a>

## FPlasticGetBranchesWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 554 · prototype

```
bool FPlasticGetBranchesWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153581)

<a id="sym-153764"></a>

## FPlasticGetBranchesWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 555 · prototype

```
bool FPlasticGetBranchesWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153582)

<a id="sym-153765"></a>

## FPlasticSwitchWorker::FPlasticSwitchWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 562 · function

```
FPlasticSwitchWorker::FPlasticSwitchWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 562–564

```
563 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
564 Пустое тело функции.
```

<a id="sym-153766"></a>

## FPlasticSwitchWorker::~FPlasticSwitchWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 565 · prototype

```
FPlasticSwitchWorker::~FPlasticSwitchWorker()
```

Явное объявление · строки 565–565

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153767"></a>

## FPlasticSwitchWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 567 · prototype

```
FName FPlasticSwitchWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153583)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153768"></a>

## FPlasticSwitchWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 568 · prototype

```
bool FPlasticSwitchWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153584)

<a id="sym-153769"></a>

## FPlasticSwitchWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 569 · prototype

```
bool FPlasticSwitchWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153585)

<a id="sym-153770"></a>

## FPlasticMergeBranchWorker::FPlasticMergeBranchWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 580 · function

```
FPlasticMergeBranchWorker::FPlasticMergeBranchWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 580–582

```
581 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
582 Пустое тело функции.
```

<a id="sym-153771"></a>

## FPlasticMergeBranchWorker::~FPlasticMergeBranchWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 583 · prototype

```
FPlasticMergeBranchWorker::~FPlasticMergeBranchWorker()
```

Явное объявление · строки 583–583

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153772"></a>

## FPlasticMergeBranchWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 585 · prototype

```
FName FPlasticMergeBranchWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153586)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153773"></a>

## FPlasticMergeBranchWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 586 · prototype

```
bool FPlasticMergeBranchWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153587)

<a id="sym-153774"></a>

## FPlasticMergeBranchWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 587 · prototype

```
bool FPlasticMergeBranchWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153588)

<a id="sym-153775"></a>

## FPlasticCreateBranchWorker::FPlasticCreateBranchWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 598 · function

```
FPlasticCreateBranchWorker::FPlasticCreateBranchWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 598–600

```
599 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
600 Пустое тело функции.
```

<a id="sym-153776"></a>

## FPlasticCreateBranchWorker::~FPlasticCreateBranchWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 601 · prototype

```
FPlasticCreateBranchWorker::~FPlasticCreateBranchWorker()
```

Явное объявление · строки 601–601

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153777"></a>

## FPlasticCreateBranchWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 603 · prototype

```
FName FPlasticCreateBranchWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153589)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153778"></a>

## FPlasticCreateBranchWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 604 · prototype

```
bool FPlasticCreateBranchWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153590)

<a id="sym-153779"></a>

## FPlasticCreateBranchWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 605 · prototype

```
bool FPlasticCreateBranchWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153591)

<a id="sym-153780"></a>

## FPlasticRenameBranchWorker::FPlasticRenameBranchWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 612 · function

```
FPlasticRenameBranchWorker::FPlasticRenameBranchWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 612–614

```
613 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
614 Пустое тело функции.
```

<a id="sym-153781"></a>

## FPlasticRenameBranchWorker::~FPlasticRenameBranchWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 615 · prototype

```
FPlasticRenameBranchWorker::~FPlasticRenameBranchWorker()
```

Явное объявление · строки 615–615

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153782"></a>

## FPlasticRenameBranchWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 617 · prototype

```
FName FPlasticRenameBranchWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153592)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153783"></a>

## FPlasticRenameBranchWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 618 · prototype

```
bool FPlasticRenameBranchWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153593)

<a id="sym-153784"></a>

## FPlasticRenameBranchWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 619 · prototype

```
bool FPlasticRenameBranchWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153594)

<a id="sym-153785"></a>

## FPlasticDeleteBranchesWorker::FPlasticDeleteBranchesWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 626 · function

```
FPlasticDeleteBranchesWorker::FPlasticDeleteBranchesWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 626–628

```
627 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
628 Пустое тело функции.
```

<a id="sym-153786"></a>

## FPlasticDeleteBranchesWorker::~FPlasticDeleteBranchesWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 629 · prototype

```
FPlasticDeleteBranchesWorker::~FPlasticDeleteBranchesWorker()
```

Явное объявление · строки 629–629

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153787"></a>

## FPlasticDeleteBranchesWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 631 · prototype

```
FName FPlasticDeleteBranchesWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153595)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153788"></a>

## FPlasticDeleteBranchesWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 632 · prototype

```
bool FPlasticDeleteBranchesWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153596)

<a id="sym-153789"></a>

## FPlasticDeleteBranchesWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 633 · prototype

```
bool FPlasticDeleteBranchesWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153597)

<a id="sym-153790"></a>

## FPlasticGetChangesetsWorker::FPlasticGetChangesetsWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 640 · function

```
FPlasticGetChangesetsWorker::FPlasticGetChangesetsWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 640–642

```
641 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
642 Пустое тело функции.
```

<a id="sym-153791"></a>

## FPlasticGetChangesetsWorker::~FPlasticGetChangesetsWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 643 · prototype

```
FPlasticGetChangesetsWorker::~FPlasticGetChangesetsWorker()
```

Явное объявление · строки 643–643

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153792"></a>

## FPlasticGetChangesetsWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 645 · prototype

```
FName FPlasticGetChangesetsWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153598)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153793"></a>

## FPlasticGetChangesetsWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 646 · prototype

```
bool FPlasticGetChangesetsWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153599)

<a id="sym-153794"></a>

## FPlasticGetChangesetsWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 647 · prototype

```
bool FPlasticGetChangesetsWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153600)

<a id="sym-153795"></a>

## FPlasticGetChangesetFilesWorker::FPlasticGetChangesetFilesWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 657 · function

```
FPlasticGetChangesetFilesWorker::FPlasticGetChangesetFilesWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 657–659

```
658 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
659 Пустое тело функции.
```

<a id="sym-153796"></a>

## FPlasticGetChangesetFilesWorker::~FPlasticGetChangesetFilesWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 660 · prototype

```
FPlasticGetChangesetFilesWorker::~FPlasticGetChangesetFilesWorker()
```

Явное объявление · строки 660–660

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153797"></a>

## FPlasticGetChangesetFilesWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 662 · prototype

```
FName FPlasticGetChangesetFilesWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153601)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153798"></a>

## FPlasticGetChangesetFilesWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 663 · prototype

```
bool FPlasticGetChangesetFilesWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153602)

<a id="sym-153799"></a>

## FPlasticGetChangesetFilesWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 664 · prototype

```
bool FPlasticGetChangesetFilesWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153603)

<a id="sym-153800"></a>

## FPlasticSyncWorker::FPlasticSyncWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 671 · function

```
FPlasticSyncWorker::FPlasticSyncWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 671–673

```
672 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
673 Пустое тело функции.
```

<a id="sym-153801"></a>

## FPlasticSyncWorker::~FPlasticSyncWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 674 · prototype

```
FPlasticSyncWorker::~FPlasticSyncWorker()
```

Явное объявление · строки 674–674

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153802"></a>

## FPlasticSyncWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 676 · prototype

```
FName FPlasticSyncWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153610)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153803"></a>

## FPlasticSyncWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 677 · prototype

```
bool FPlasticSyncWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153611)

<a id="sym-153804"></a>

## FPlasticSyncWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 678 · prototype

```
bool FPlasticSyncWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153612)

<a id="sym-153805"></a>

## FPlasticUpdateStatusWorker::FPlasticUpdateStatusWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 689 · function

```
FPlasticUpdateStatusWorker::FPlasticUpdateStatusWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 689–691

```
690 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
691 Пустое тело функции.
```

<a id="sym-153806"></a>

## FPlasticUpdateStatusWorker::~FPlasticUpdateStatusWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 692 · prototype

```
FPlasticUpdateStatusWorker::~FPlasticUpdateStatusWorker()
```

Явное объявление · строки 692–692

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153807"></a>

## FPlasticUpdateStatusWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 694 · prototype

```
FName FPlasticUpdateStatusWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153604)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153808"></a>

## FPlasticUpdateStatusWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 695 · prototype

```
bool FPlasticUpdateStatusWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153605)

<a id="sym-153809"></a>

## FPlasticUpdateStatusWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 696 · prototype

```
bool FPlasticUpdateStatusWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153606)

<a id="sym-153810"></a>

## FPlasticCopyWorker::FPlasticCopyWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 707 · function

```
FPlasticCopyWorker::FPlasticCopyWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 707–709

```
708 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
709 Пустое тело функции.
```

<a id="sym-153811"></a>

## FPlasticCopyWorker::~FPlasticCopyWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 710 · prototype

```
FPlasticCopyWorker::~FPlasticCopyWorker()
```

Явное объявление · строки 710–710

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153812"></a>

## FPlasticCopyWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 712 · prototype

```
FName FPlasticCopyWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153607)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153813"></a>

## FPlasticCopyWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 713 · prototype

```
bool FPlasticCopyWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153608)

<a id="sym-153814"></a>

## FPlasticCopyWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 714 · prototype

```
bool FPlasticCopyWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153609)

<a id="sym-153815"></a>

## FPlasticResolveWorker::FPlasticResolveWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 725 · function

```
FPlasticResolveWorker::FPlasticResolveWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 725–727

```
726 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
727 Пустое тело функции.
```

<a id="sym-153816"></a>

## FPlasticResolveWorker::~FPlasticResolveWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 728 · prototype

```
FPlasticResolveWorker::~FPlasticResolveWorker()
```

Явное объявление · строки 728–728

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153817"></a>

## FPlasticResolveWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 729 · prototype

```
FName FPlasticResolveWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153613)

<a id="sym-153818"></a>

## FPlasticResolveWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 730 · prototype

```
bool FPlasticResolveWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153614)

<a id="sym-153819"></a>

## FPlasticResolveWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 731 · prototype

```
bool FPlasticResolveWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153615)

<a id="sym-153820"></a>

## FPlasticGetPendingChangelistsWorker::FPlasticGetPendingChangelistsWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 741 · function

```
FPlasticGetPendingChangelistsWorker::FPlasticGetPendingChangelistsWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 741–743

```
742 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
743 Пустое тело функции.
```

<a id="sym-153821"></a>

## FPlasticGetPendingChangelistsWorker::~FPlasticGetPendingChangelistsWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 744 · prototype

```
FPlasticGetPendingChangelistsWorker::~FPlasticGetPendingChangelistsWorker()
```

Явное объявление · строки 744–744

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153822"></a>

## FPlasticGetPendingChangelistsWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 746 · prototype

```
FName FPlasticGetPendingChangelistsWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153616)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153823"></a>

## FPlasticGetPendingChangelistsWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 747 · prototype

```
bool FPlasticGetPendingChangelistsWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153617)

<a id="sym-153824"></a>

## FPlasticGetPendingChangelistsWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 748 · prototype

```
bool FPlasticGetPendingChangelistsWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153620)

<a id="sym-153825"></a>

## FPlasticNewChangelistWorker::FPlasticNewChangelistWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 763 · prototype

```
FPlasticNewChangelistWorker::FPlasticNewChangelistWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

[Разбор связанной реализации](symbols-0154.md#sym-153628)

<a id="sym-153826"></a>

## FPlasticNewChangelistWorker::~FPlasticNewChangelistWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 764 · prototype

```
FPlasticNewChangelistWorker::~FPlasticNewChangelistWorker()
```

Явное объявление · строки 764–764

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153827"></a>

## FPlasticNewChangelistWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 766 · prototype

```
FName FPlasticNewChangelistWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153629)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153828"></a>

## FPlasticNewChangelistWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 767 · prototype

```
bool FPlasticNewChangelistWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153630)

<a id="sym-153829"></a>

## FPlasticNewChangelistWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 768 · prototype

```
bool FPlasticNewChangelistWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153631)

<a id="sym-153830"></a>

## FPlasticDeleteChangelistWorker::FPlasticDeleteChangelistWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 782 · function

```
FPlasticDeleteChangelistWorker::FPlasticDeleteChangelistWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 782–784

```
783 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
784 Пустое тело функции.
```

<a id="sym-153831"></a>

## FPlasticDeleteChangelistWorker::~FPlasticDeleteChangelistWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 785 · prototype

```
FPlasticDeleteChangelistWorker::~FPlasticDeleteChangelistWorker()
```

Явное объявление · строки 785–785

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153832"></a>

## FPlasticDeleteChangelistWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 787 · prototype

```
FName FPlasticDeleteChangelistWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153632)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153833"></a>

## FPlasticDeleteChangelistWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 788 · prototype

```
bool FPlasticDeleteChangelistWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153633)

<a id="sym-153834"></a>

## FPlasticDeleteChangelistWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 789 · prototype

```
bool FPlasticDeleteChangelistWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153634)

<a id="sym-153835"></a>

## FPlasticEditChangelistWorker::FPlasticEditChangelistWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 798 · function

```
FPlasticEditChangelistWorker::FPlasticEditChangelistWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 798–800

```
799 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
800 Пустое тело функции.
```

<a id="sym-153836"></a>

## FPlasticEditChangelistWorker::~FPlasticEditChangelistWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 801 · prototype

```
FPlasticEditChangelistWorker::~FPlasticEditChangelistWorker()
```

Явное объявление · строки 801–801

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153837"></a>

## FPlasticEditChangelistWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 803 · prototype

```
FName FPlasticEditChangelistWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153635)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153838"></a>

## FPlasticEditChangelistWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 804 · prototype

```
bool FPlasticEditChangelistWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153636)

<a id="sym-153839"></a>

## FPlasticEditChangelistWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 805 · prototype

```
bool FPlasticEditChangelistWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153637)

<a id="sym-153840"></a>

## FPlasticReopenWorker::FPlasticReopenWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 818 · function

```
FPlasticReopenWorker::FPlasticReopenWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 818–820

```
819 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
820 Пустое тело функции.
```

<a id="sym-153841"></a>

## FPlasticReopenWorker::~FPlasticReopenWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 821 · prototype

```
FPlasticReopenWorker::~FPlasticReopenWorker()
```

Явное объявление · строки 821–821

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153842"></a>

## FPlasticReopenWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 823 · prototype

```
FName FPlasticReopenWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153638)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153843"></a>

## FPlasticReopenWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 824 · prototype

```
bool FPlasticReopenWorker::Execute(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153639)

<a id="sym-153844"></a>

## FPlasticReopenWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 825 · prototype

```
bool FPlasticReopenWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153640)

<a id="sym-153845"></a>

## FPlasticShelveWorker::FPlasticShelveWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 838 · function

```
FPlasticShelveWorker::FPlasticShelveWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 838–840

```
839 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
840 Пустое тело функции.
```

<a id="sym-153846"></a>

## FPlasticShelveWorker::~FPlasticShelveWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 841 · prototype

```
FPlasticShelveWorker::~FPlasticShelveWorker()
```

Явное объявление · строки 841–841

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153847"></a>

## FPlasticShelveWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 844 · prototype

```
FName FPlasticShelveWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153643)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153848"></a>

## FPlasticShelveWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 845 · prototype

```
bool FPlasticShelveWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153644)

<a id="sym-153849"></a>

## FPlasticShelveWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 846 · prototype

```
bool FPlasticShelveWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153646)

<a id="sym-153850"></a>

## FPlasticUnshelveWorker::FPlasticUnshelveWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 867 · function

```
FPlasticUnshelveWorker::FPlasticUnshelveWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 867–869

```
868 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
869 Пустое тело функции.
```

<a id="sym-153851"></a>

## FPlasticUnshelveWorker::~FPlasticUnshelveWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 870 · prototype

```
FPlasticUnshelveWorker::~FPlasticUnshelveWorker()
```

Явное объявление · строки 870–870

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153852"></a>

## FPlasticUnshelveWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 873 · prototype

```
FName FPlasticUnshelveWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153647)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153853"></a>

## FPlasticUnshelveWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 874 · prototype

```
bool FPlasticUnshelveWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153648)

<a id="sym-153854"></a>

## FPlasticUnshelveWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 875 · prototype

```
bool FPlasticUnshelveWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153650)

<a id="sym-153855"></a>

## FPlasticDeleteShelveWorker::FPlasticDeleteShelveWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 888 · function

```
FPlasticDeleteShelveWorker::FPlasticDeleteShelveWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 888–890

```
889 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
890 Пустое тело функции.
```

<a id="sym-153856"></a>

## FPlasticDeleteShelveWorker::~FPlasticDeleteShelveWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 891 · prototype

```
FPlasticDeleteShelveWorker::~FPlasticDeleteShelveWorker()
```

Явное объявление · строки 891–891

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153857"></a>

## FPlasticDeleteShelveWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 894 · prototype

```
FName FPlasticDeleteShelveWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153651)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153858"></a>

## FPlasticDeleteShelveWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 895 · prototype

```
bool FPlasticDeleteShelveWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153652)

<a id="sym-153859"></a>

## FPlasticDeleteShelveWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 896 · prototype

```
bool FPlasticDeleteShelveWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153654)

<a id="sym-153860"></a>

## FPlasticGetChangelistDetailsWorker::FPlasticGetChangelistDetailsWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 912 · function

```
FPlasticGetChangelistDetailsWorker::FPlasticGetChangelistDetailsWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 912–914

```
913 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
914 Пустое тело функции.
```

<a id="sym-153861"></a>

## FPlasticGetChangelistDetailsWorker::~FPlasticGetChangelistDetailsWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 915 · prototype

```
FPlasticGetChangelistDetailsWorker::~FPlasticGetChangelistDetailsWorker()
```

Явное объявление · строки 915–915

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153862"></a>

## FPlasticGetChangelistDetailsWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 918 · prototype

```
FName FPlasticGetChangelistDetailsWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153657)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153863"></a>

## FPlasticGetChangelistDetailsWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 919 · prototype

```
bool FPlasticGetChangelistDetailsWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153658)

<a id="sym-153864"></a>

## FPlasticGetChangelistDetailsWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 920 · prototype

```
bool FPlasticGetChangelistDetailsWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153659)

<a id="sym-153865"></a>

## FPlasticGetFileWorker::FPlasticGetFileWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 926 · function

```
FPlasticGetFileWorker::FPlasticGetFileWorker(FPlasticSourceControlProvider & InSourceControlProvider)
```

AST · строки 926–928

```
927 Инициализирует — : IPlasticSourceControlWorker(InSourceControlProvider)
928 Пустое тело функции.
```

<a id="sym-153866"></a>

## FPlasticGetFileWorker::~FPlasticGetFileWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 929 · prototype

```
FPlasticGetFileWorker::~FPlasticGetFileWorker()
```

Явное объявление · строки 929–929

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-153867"></a>

## FPlasticGetFileWorker::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 932 · prototype

```
FName FPlasticGetFileWorker::GetName() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153660)

Комментарий исходника

```
IPlasticSourceControlWorker interface
```

<a id="sym-153868"></a>

## FPlasticGetFileWorker::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 933 · prototype

```
bool FPlasticGetFileWorker::Execute(FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153661)

<a id="sym-153869"></a>

## FPlasticGetFileWorker::UpdateStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlOperations.h, строка 934 · prototype

```
bool FPlasticGetFileWorker::UpdateStates()
```

[Разбор связанной реализации](symbols-0154.md#sym-153662)

<a id="sym-153870"></a>

## PlasticSourceControlParsers::ParseProfileInfo

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 36 · function

```
bool PlasticSourceControlParsers::ParseProfileInfo(TArray<FString> & InResults,const FString & InServerUrl,FString & OutUserName)
```

AST · строки 36–53

```
38 Перебор — for (const FString& Result : InResults)
40   Объявляет — TArray<FString> ProfileInfos;
41   Вызывает Result.ParseIntoArray(ProfileInfos, FILE_STATUS_SEPARATOR, false)
42   Если (ProfileInfos.Num() == 2)
44     Если (ProfileInfos[0] == InServerUrl)
46       Записывает в OutUserName значение ProfileInfos[1]
47       Возвращает true
52 Возвращает false
```

<a id="sym-153871"></a>

## PlasticSourceControlParsers::ParseWorkspaceInfo

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 62 · function

```
bool PlasticSourceControlParsers::ParseWorkspaceInfo(TArray<FString> & InResults,FString & OutWorkspaceSelector,FString & OutBranchName,FString & OutRepositoryName,FString & OutServerUrl)
```

AST · строки 62–128

```
64 Если (InResults.Num() == 0)
66   Возвращает false
69 Объявляет — static const FString BranchPrefix(TEXT("Branch "));
70 Объявляет — static const FString ChangesetPrefix(TEXT("Changeset "));
71 Объявляет — static const FString LabelPrefix(TEXT("Label "));
72 Объявляет — static const FString RepPrefix(TEXT("rep:"));
73 Объявляет — static const FString RepserverPrefix(TEXT("repserver:"));
74 Объявляет — bool bIsABranch = false;
75 Объявляет — FString& WorkspaceInfo = InResults[0];
76 Если (WorkspaceInfo.StartsWith(BranchPrefix, ESearchCase::CaseSensitive))
78   Записывает в bIsABranch значение true
79   Вызывает WorkspaceInfo.RightChopInline(BranchPrefix.Len())
81 Иначе
81   Если (WorkspaceInfo.StartsWith(ChangesetPrefix, ESearchCase::CaseSensitive))
83     Вызывает WorkspaceInfo.RightChopInline(ChangesetPrefix.Len())
85   Иначе
85     Если (WorkspaceInfo.StartsWith(LabelPrefix, ESearchCase::CaseSensitive))
87       Вызывает WorkspaceInfo.RightChopInline(LabelPrefix.Len())
89     Иначе
91       Возвращает false
94 Объявляет — TArray<FString> WorkspaceInfos;
95 Вызывает WorkspaceInfo.ParseIntoArray(WorkspaceInfos, TEXT("@"), false)
96 Если (WorkspaceInfos.Num() >= 3)
98   Записывает в OutWorkspaceSelector значение MoveTemp(WorkspaceInfos[0])
99   Если (bIsABranch)
101     Записывает в OutBranchName значение OutWorkspaceSelector
103   Записывает в OutRepositoryName значение MoveTemp(WorkspaceInfos[1])
104   Записывает в OutServerUrl значение MoveTemp(WorkspaceInfos[2])
106   Если (OutRepositoryName.StartsWith(RepPrefix, ESearchCase::CaseSensitive))
108     Вызывает OutRepositoryName.RightChopInline(RepPrefix.Len())
111   Если (OutServerUrl.StartsWith(RepserverPrefix, ESearchCase::CaseSensitive))
113     Вызывает OutServerUrl.RightChopInline(RepserverPrefix.Len())
116   Если (WorkspaceInfos.Num() > 3)
118     Вызывает OutServerUrl.Append(TEXT("@"))
119     Вызывает OutServerUrl.Append(MoveTemp(WorkspaceInfos[3]))
122 Иначе
124   Возвращает false
127 Возвращает true
```

<a id="sym-153872"></a>

## PlasticSourceControlParsers::GetChangesetFromWorkspaceStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 140 · function

```
bool PlasticSourceControlParsers::GetChangesetFromWorkspaceStatus(const TArray<FString> & InResults,int32 & OutChangeset)
```

AST · строки 140–155

```
142 Если (InResults.Num() > 0)
144   Объявляет — const FString& WorkspaceStatus = InResults[0];
145   Объявляет — TArray<FString> WorkspaceInfos;
146   Вызывает WorkspaceStatus.ParseIntoArray(WorkspaceInfos, FILE_STATUS_SEPARATOR, false)
147   Если (WorkspaceInfos.Num() >= 4)
149     Записывает в OutChangeset значение FCString::Atoi(*WorkspaceInfos[1])
150     Возвращает true
154 Возвращает false
```

<a id="sym-153873"></a>

## PlasticSourceControlParsers::StateFromStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 166 · function

```
EWorkspaceState PlasticSourceControlParsers::StateFromStatus(const FString & InFileStatus,const bool bInUsesCheckedOutChanged)
```

AST · строки 166–229

```
168 Объявляет — EWorkspaceState State;
170 Если (InFileStatus == TEXT("CH"))
172   Записывает в State значение EWorkspaceState::Changed
174 Иначе
174   Если (InFileStatus == TEXT("CO"))
177     Если (bInUsesCheckedOutChanged)
179       Записывает в State значение EWorkspaceState::CheckedOutUnchanged
181     Иначе
183       Записывает в State значение EWorkspaceState::CheckedOutChanged
186   Иначе
186     Если (InFileStatus == TEXT("CO+CH"))
188       Записывает в State значение EWorkspaceState::CheckedOutChanged
190     Иначе
190       Если (InFileStatus.Contains(TEXT("CP")))
192         Записывает в State значение EWorkspaceState::Copied
194       Иначе
194         Если (InFileStatus.Contains(TEXT("MV")))
196           Записывает в State значение EWorkspaceState::Moved
198         Иначе
198           Если (InFileStatus.Contains(TEXT("RP")))
200             Записывает в State значение EWorkspaceState::Replaced
202           Иначе
202             Если (InFileStatus == TEXT("AD"))
204               Записывает в State значение EWorkspaceState::Added
206             Иначе
206               Если ((InFileStatus == TEXT("PR")) || (InFileStatus == TEXT("LM")))
208                 Записывает в State значение EWorkspaceState::Private
210               Иначе
210                 Если (InFileStatus == TEXT("IG"))
212                   Записывает в State значение EWorkspaceState::Ignored
214                 Иначе
214                   Если (InFileStatus == TEXT("DE"))
216                     Записывает в State значение EWorkspaceState::Deleted
218                   Иначе
218                     Если (InFileStatus.Contains(TEXT("LD")))
220                       Записывает в State значение EWorkspaceState::LocallyDeleted
222                     Иначе
224                       Вызывает UE_LOGF(LogSourceControl, Warning, "Unknown file status '%ls'", *InFileStatus)
225                       Записывает в State значение EWorkspaceState::Unknown
228 Возвращает State
```

<a id="sym-153874"></a>

## PlasticSourceControlParsers::StateFromStatusResult

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 244 · function

```
FPlasticSourceControlState PlasticSourceControlParsers::StateFromStatusResult(const FString & InResult,const bool bInUsesCheckedOutChanged)
```

AST · строки 244–269

```
246 Объявляет — TArray<FString> ResultElements;
247 Вызывает InResult.ParseIntoArray(ResultElements, FILE_STATUS_SEPARATOR, false)
248 Если (ResultElements.Num() >= 4)
250   Объявляет — EWorkspaceState WorkspaceState = StateFromStatus(ResultElements[0], bInUsesCheckedOutChanged);
251   Если (WorkspaceState == EWorkspaceState::Moved)
254     Объявляет — FString& File = ResultElements[3];
255     Объявляет — FPlasticSourceControlState State(MoveTemp(File), WorkspaceState);
256     Записывает в State.MovedFrom значение MoveTemp(ResultElements[2])
257     Возвращает State
259   Иначе
261     Объявляет — FString& File = ResultElements[1];
262     Возвращает FPlasticSourceControlState(MoveTemp(File), WorkspaceState)
266 Вызывает UE_LOGF(LogSourceControl, Warning, "%ls", *InResult)
268 Возвращает FPlasticSourceControlState(FString())
```

<a id="sym-153875"></a>

## PlasticSourceControlParsers::ParseFileStatusResult

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 298 · function

```
void PlasticSourceControlParsers::ParseFileStatusResult(TArray<FString> && InFiles,const TArray<FString> & InResults,TArray<FPlasticSourceControlState> & OutStates)
```

AST · строки 298–360

```
300 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseFileStatusResult)
302 Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
303 Объявляет — const bool bUsesCheckedOutChanged = Provider.GetPlasticScmVersion() >= PlasticSourceControlVersions::StatusIsCheckedOutChanged;
306 Объявляет — TMap<FString, FPlasticSourceControlState> FileToStateMap;
307 Вызывает FileToStateMap.Reserve(InResults.Num())
308 Перебор — for (const FString& InResult : InResults)
310   Объявляет — FPlasticSourceControlState State = StateFromStatusResult(InResult, bUsesCheckedOutChanged);
311   Вызывает FileToStateMap.Add(State.LocalFilename, MoveTemp(State))
315 Перебор — for (FString& InFile : InFiles)
317   Объявляет — FPlasticSourceControlState FileState(MoveTemp(InFile));
318   Объявляет — const FString& File = FileState.LocalFilename;
321   Если (FPlasticSourceControlState* State = FileToStateMap.Find(File))
324     Записывает в FileState.WorkspaceState значение State->WorkspaceState
327     Если (EWorkspaceState::Moved == FileState.WorkspaceState)
329       Записывает в FileState.MovedFrom значение State->MovedFrom
332   Иначе
335     Если (FPaths::FileExists(File))
338       Записывает в FileState.WorkspaceState значение EWorkspaceState::Controlled
340     Иначе
343       Записывает в FileState.WorkspaceState значение EWorkspaceState::Private
348   Если (OutStates.Num() < 20)
350     Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls = %d:%ls", *File, static_cast<uint32>(FileState.WorkspaceState), FileState.ToString())
353   Вызывает OutStates.Add(MoveTemp(FileState))
356 Если (OutStates.Num() > 20)
358   Вызывает UE_LOGF(LogSourceControl, Verbose, "[...] %d more files", OutStates.Num() - 20)
```

<a id="sym-153876"></a>

## PlasticSourceControlParsers::ParseDirectoryStatusResult

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 377 · function

```
void PlasticSourceControlParsers::ParseDirectoryStatusResult(const FString & InDir,const TArray<FString> & InResults,TArray<FPlasticSourceControlState> & OutStates)
```

AST · строки 377–433

```
379 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseDirectoryStatusResult)
381 Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
382 Объявляет — const bool bUsesCheckedOutChanged = Provider.GetPlasticScmVersion() >= PlasticSourceControlVersions::StatusIsCheckedOutChanged;
385 Объявляет — TArray<FSourceControlStateRef> CachedStates = Provider.GetCachedStateByPredicate([&InDir](const FSourceControlStateRef& InState) { TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> State = StaticCastSharedRef<FPlasticSourceControlState>(InState); return (State->WorkspaceState != EWorkspaceState::Unknown) && (State->WorkspaceState != EWorkspaceState::Controlled) && InState->GetFilename().StartsWith(InDir); });
391 Перебор — for (const FString& InResult : InResults)
393   Объявляет — FPlasticSourceControlState FileState = StateFromStatusResult(InResult, bUsesCheckedOutChanged);
394   Если (!FileState.LocalFilename.IsEmpty())
396     Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls = %d:%ls", *FileState.LocalFilename, static_cast<uint32>(FileState.WorkspaceState), FileState.ToString())
399     Вызывает CachedStates.RemoveAll([&CachedStates, &FileState](FSourceControlStateRef& PreviousState) { return PreviousState->GetFilename().Equals(FileState.GetFilename(), ESearchCase::IgnoreCase); })
403     Вызывает OutStates.Add(MoveTemp(FileState))
408 Перебор — for (const auto& CachedState : CachedStates)
410   Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> State = StaticCastSharedRef<FPlasticSourceControlState>(CachedState);
412   Если (State->IsDeleted() && !FPaths::FileExists(State->GetFilename()))
415     Вызывает Provider.RemoveFileFromCache(State->GetFilename())
417   Иначе
420     Записывает в State->WorkspaceState значение EWorkspaceState::Controlled
424   Если (State->Changelist.IsInitialized())
427     Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = Provider.GetStateInternal(State->Changelist);
428     Вызывает ChangelistState->Files.Remove(State)
430     Вызывает State->Changelist.Reset()
```

<a id="sym-153877"></a>

## PlasticSourceControlParsers::ParseDirectoryStatusResult::__anona4c16e2a0102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 385 · function

```
PlasticSourceControlParsers::ParseDirectoryStatusResult::__anona4c16e2a0102(const FSourceControlStateRef& InState)
```

Лямбда AST · строки 385–388

```
385 Захват лямбды — [&InDir]
386 Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> State = StaticCastSharedRef<FPlasticSourceControlState>(InState);
387 Возвращает (State->WorkspaceState != EWorkspaceState::Unknown) && (State->WorkspaceState != EWorkspaceState::Controlled) && InState->GetFilename().StartsWith(InDir)
```

<a id="sym-153878"></a>

## PlasticSourceControlParsers::ParseDirectoryStatusResult::__anona4c16e2a0202

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 399 · function

```
PlasticSourceControlParsers::ParseDirectoryStatusResult::__anona4c16e2a0202(FSourceControlStateRef& PreviousState)
```

Лямбда AST · строки 399–401

```
399 Захват лямбды — [&CachedStates, &FileState]
400 Возвращает PreviousState->GetFilename().Equals(FileState.GetFilename(), ESearchCase::IgnoreCase)
```

<a id="sym-153879"></a>

## PlasticSourceControlParsers::FFileVisitor::Visit

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 439 · function

```
bool PlasticSourceControlParsers::FFileVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 439–446

```
441 Если (!bIsDirectory)
443   Вызывает Files.Add(FilenameOrDirectory)
445 Возвращает true
```

<a id="sym-153880"></a>

## PlasticSourceControlParsers::ParseLockInfo

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 451 · function

```
FPlasticSourceControlLock PlasticSourceControlParsers::ParseLockInfo(const FString & InResult)
```

AST · строки 451–470

```
453 Объявляет — FPlasticSourceControlLock Lock;
454 Объявляет — TArray<FString> SmartLockInfos;
455 Объявляет — const int32 NbElmts = InResult.ParseIntoArray(SmartLockInfos, FILE_STATUS_SEPARATOR, false);
456 Если (NbElmts >= 12)
458   Записывает в Lock.ItemId значение FCString::Atoi(*SmartLockInfos[1])
459   Вызывает FDateTime::ParseIso8601(*SmartLockInfos[3], Lock.Date)
460   Записывает в Lock.DestinationBranch значение MoveTemp(SmartLockInfos[4])
461   Записывает в Lock.Branch значение MoveTemp(SmartLockInfos[6])
462   Записывает в Lock.Status значение MoveTemp(SmartLockInfos[8])
463   Записывает в Lock.bIsLocked значение (Lock.Status == TEXT("Locked"))
465   Записывает в Lock.Owner значение MoveTemp(SmartLockInfos[9])
466   Записывает в Lock.Workspace значение MoveTemp(SmartLockInfos[10])
467   Записывает в Lock.Path значение MoveTemp(SmartLockInfos[11])
469 Возвращает Lock
```

<a id="sym-153881"></a>

## PlasticSourceControlParsers::FPlasticFileinfoParser::FPlasticFileinfoParser

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 477 · function

```
PlasticSourceControlParsers::FPlasticFileinfoParser::FPlasticFileinfoParser(const FString & InResult)
```

AST · строки 477–490

```
479 Объявляет — TArray<FString> Fileinfos;
480 Вызывает InResult.ParseIntoArray(Fileinfos, TEXT(";"), false)
481 Если (Fileinfos.Num() == 6)
483   Записывает в RevisionChangeset значение FCString::Atoi(*Fileinfos[0])
484   Записывает в RevisionHeadChangeset значение FCString::Atoi(*Fileinfos[1])
485   Записывает в RepSpec значение MoveTemp(Fileinfos[2])
486   Записывает в LockedBy значение PlasticSourceControlUtils::UserNameToDisplayName(MoveTemp(Fileinfos[3]))
487   Записывает в LockedWhere значение MoveTemp(Fileinfos[4])
488   Записывает в ServerPath значение MoveTemp(Fileinfos[5])
```

<a id="sym-153882"></a>

## PlasticSourceControlParsers::FindMatchingLocks

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 505 · function

```
TArray<FPlasticSourceControlLockRef> PlasticSourceControlParsers::FindMatchingLocks(const TArray<FPlasticSourceControlLockRef> & InLocks,const FString & InPath)
```

AST · строки 505–516

```
507 Объявляет — TArray<FPlasticSourceControlLockRef> MatchingLocks;
508 Цикл — for (int i = 0; i < InLocks.Num(); i++)
510   Если (InLocks[i]->Path == InPath)
512     Вызывает MatchingLocks.Add(InLocks[i])
515 Возвращает MatchingLocks
```

<a id="sym-153883"></a>

## PlasticSourceControlParsers::ConcatStrings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 518 · function

```
void PlasticSourceControlParsers::ConcatStrings(FString & InOutString,const TCHAR * InSeparator,const FString & InOther)
```

AST · строки 518–525

```
520 Если (!InOutString.IsEmpty())
522   Обновляет InOutString операцией += с InSeparator
524 Обновляет InOutString операцией += с InOther
```

<a id="sym-153884"></a>

## PlasticSourceControlParsers::ParseFileinfoResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 534 · function

```
void PlasticSourceControlParsers::ParseFileinfoResults(const TArray<FString> & InResults,TArray<FPlasticSourceControlState> & InOutStates)
```

AST · строки 534–605

```
536 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseFileinfoResults)
538 Вызывает ensureMsgf(InResults.Num() == InOutStates.Num(), TEXT("The fileinfo command should gives the same number of infos as the status command"))
540 Объявляет — const FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
542 Объявляет — const FString& BranchName = Provider.GetBranchName();
544 Объявляет — TArray<FPlasticSourceControlLockRef> Locks;
545 Если (Provider.GetPlasticScmVersion() >= PlasticSourceControlVersions::SmartLocks)
548   Объявляет — const bool bForAllDestBranches = false;
549   Вызывает PlasticSourceControlUtils::RunListLocks(Provider, bForAllDestBranches, Locks)
553 Цикл — for (int32 IdxResult = 0; IdxResult < InResults.Num(); IdxResult++)
555   Объявляет — const FString& Fileinfo = InResults[IdxResult];
556   Объявляет — FPlasticSourceControlState& FileState = InOutStates[IdxResult];
557   Объявляет — const FString& File = FileState.LocalFilename;
558   Объявляет — FPlasticFileinfoParser FileinfoParser(Fileinfo);
560   Записывает в FileState.LocalRevisionChangeset значение FileinfoParser.RevisionChangeset
561   Записывает в FileState.DepotRevisionChangeset значение FileinfoParser.RevisionHeadChangeset
562   Записывает в FileState.RepSpec значение FileinfoParser.RepSpec
566   Объявляет — const TArray<FPlasticSourceControlLockRef> MatchingLocks = FindMatchingLocks(Locks, FileinfoParser.ServerPath);
567   Перебор — for (auto& Lock : MatchingLocks)
570     Если (Lock->bIsLocked)
572       Вызывает ConcatStrings(FileState.LockedBy, TEXT(", "), PlasticSourceControlUtils::UserNameToDisplayName(Lock->Owner))
576     Иначе
576       Если (Lock->Branch != BranchName)
578         Вызывает ConcatStrings(FileState.RetainedBy, TEXT(", "), PlasticSourceControlUtils::UserNameToDisplayName(Lock->Owner))
580     Вызывает ConcatStrings(FileState.LockedWhere, TEXT(", "), Lock->Workspace)
581     Вызывает ConcatStrings(FileState.LockedBranch, TEXT(", "), Lock->Branch)
586     Если (MatchingLocks.Num() == 1)
588       Записывает в FileState.LockedId значение Lock->ItemId
591     Записывает в FileState.LockedDate значение Lock->Date
595   Если (IdxResult < 20)
597     Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls: %d;%d %ls by '%ls' (%ls)", *File, FileState.LocalRevisionChangeset, FileState.DepotRevisionChangeset, *FileState.RepSpec, *FileState.LockedBy, *FileState.LockedWhere)
601 Если (InResults.Num() > 20)
603   Вызывает UE_LOGF(LogSourceControl, Verbose, "[...] %d more files", InResults.Num() - 20)
```

<a id="sym-153885"></a>

## PlasticSourceControlParsers::FPlasticMergeConflictParser::FPlasticMergeConflictParser

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 609 · function

```
PlasticSourceControlParsers::FPlasticMergeConflictParser::FPlasticMergeConflictParser(const FString & InResult)
```

AST · строки 609–631

```
611 Объявляет — static const FString FILE_CONFLICT(TEXT("FILE_CONFLICT "));
612 Если (InResult.StartsWith(FILE_CONFLICT, ESearchCase::CaseSensitive))
614   Объявляет — FString Temp = InResult.RightChop(FILE_CONFLICT.Len());
615   Объявляет — int32 WhitespaceIndex;
616   Если (Temp.FindChar(TEXT(' '), WhitespaceIndex))
618     Записывает в Filename значение Temp.Left(WhitespaceIndex)
620   Вызывает Temp.RightChopInline(WhitespaceIndex + 1)
621   Если (Temp.FindChar(TEXT(' '), WhitespaceIndex))
623     Записывает в BaseChangeset значение Temp.Left(WhitespaceIndex)
625   Вызывает Temp.RightChopInline(WhitespaceIndex + 1)
626   Если (Temp.FindChar(TEXT(' '), WhitespaceIndex))
628     Записывает в SourceChangeset значение Temp.Left(WhitespaceIndex)
```

<a id="sym-153886"></a>

## PlasticSourceControlParsers::FileStateToAction

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 641 · function

```
FString PlasticSourceControlParsers::FileStateToAction(const EWorkspaceState InState)
```

AST · строки 641–658

```
643 Выбор ветви — switch (InState)
645   Ветка EWorkspaceState::Added
646     Возвращает SourceControlActionAdded
647   Ветка EWorkspaceState::Deleted
648     Возвращает SourceControlActionDeleted
649   Ветка EWorkspaceState::Moved
650   Ветка EWorkspaceState::Copied
651     Возвращает SourceControlActionMoved
652   Ветка EWorkspaceState::Replaced
653     Возвращает SourceControlActionMerged
654   Ветка EWorkspaceState::CheckedOutChanged
655   Ветка default
656     Возвращает SourceControlActionChanged
```

<a id="sym-153887"></a>

## PlasticSourceControlParsers::DecodeXmlEntities

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 661 · function

```
FString PlasticSourceControlParsers::DecodeXmlEntities(const FString & InString)
```

AST · строки 661–674

```
663 Объявляет — FString String = InString;
664 Объявляет — int32 AmpIdx;
665 Если (String.FindChar(TEXT('&'), AmpIdx))
667   Вызывает String.ReplaceInline(TEXT("&amp;"), TEXT("&"), ESearchCase::CaseSensitive)
668   Вызывает String.ReplaceInline(TEXT("&quot;"), TEXT("\""), ESearchCase::CaseSensitive)
669   Вызывает String.ReplaceInline(TEXT("&apos;"), TEXT("'"), ESearchCase::CaseSensitive)
670   Вызывает String.ReplaceInline(TEXT("&lt;"), TEXT("<"), ESearchCase::CaseSensitive)
671   Вызывает String.ReplaceInline(TEXT("&gt;"), TEXT(">"), ESearchCase::CaseSensitive)
673 Возвращает String
```

<a id="sym-153888"></a>

## PlasticSourceControlParsers::ParseMovedFrom

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 682 · function

```
FString PlasticSourceControlParsers::ParseMovedFrom(const FXmlNode * InBranchNode)
```

AST · строки 682–699

```
684 Объявляет — FString MovedFrom;
686 Если (InBranchNode != nullptr)
688   Объявляет — static const int32 MovedFromPrefixLen = FString("Moved from /").Len();
689   Записывает в MovedFrom значение InBranchNode->GetContent().RightChop(MovedFromPrefixLen)
691   Объявляет — const int32 MovedToIndex = MovedFrom.Find(TEXT(" to "), ESearchCase::CaseSensitive);
692   Если (MovedToIndex != INDEX_NONE)
694     Вызывает MovedFrom.LeftInline(MovedToIndex)
698 Возвращает MovedFrom
```

<a id="sym-153889"></a>

## PlasticSourceControlParsers::ParseHistoryResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 771 · function

```
bool PlasticSourceControlParsers::ParseHistoryResults(const bool bInUpdateHistory,const FXmlFile & InXmlResult,TArray<FPlasticSourceControlState> & InOutStates)
```

AST · строки 771–962

```
773 Объявляет — const FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
774 Объявляет — const FString& WorkspaceRoot = Provider.GetPathToWorkspaceRoot();
775 Объявляет — const FString RootRepSpec = FString::Printf(TEXT("%s@%s"), *Provider.GetRepositoryName(), *Provider.GetServerUrl());
776 Объявляет — const FString CurrentBranch = Provider.GetBranchName();
778 Объявляет — static const FString RevisionHistoriesResult(TEXT("RevisionHistoriesResult"));
779 Объявляет — static const FString RevisionHistories(TEXT("RevisionHistories"));
780 Объявляет — static const FString RevisionHistory(TEXT("RevisionHistory"));
781 Объявляет — static const FString ItemName(TEXT("ItemName"));
782 Объявляет — static const FString Revisions(TEXT("Revisions"));
783 Объявляет — static const FString Revision(TEXT("Revision"));
784 Объявляет — static const FString Branch(TEXT("Branch"));
785 Объявляет — static const FString CreationDate(TEXT("CreationDate"));
786 Объявляет — static const FString RevisionType(TEXT("RevisionType"));
787 Объявляет — static const FString ChangesetNumber(TEXT("ChangesetNumber"));
788 Объявляет — static const FString Owner(TEXT("Owner"));
789 Объявляет — static const FString Comment(TEXT("Comment"));
790 Объявляет — static const FString Size(TEXT("Size"));
791 Объявляет — static const FString Hash(TEXT("Hash"));
793 Объявляет — const FXmlNode* RevisionHistoriesResultNode = InXmlResult.GetRootNode();
794 Если (RevisionHistoriesResultNode == nullptr || RevisionHistoriesResultNode->GetTag() != RevisionHistoriesResult)
796   Возвращает false
799 Объявляет — const FXmlNode* RevisionHistoriesNode = RevisionHistoriesResultNode->FindChildNode(RevisionHistories);
800 Если (RevisionHistoriesNode == nullptr)
802   Возвращает false
805 Объявляет — const TArray<FXmlNode*>& RevisionHistoryNodes = RevisionHistoriesNode->GetChildrenNodes();
806 Перебор — for (const FXmlNode* RevisionHistoryNode : RevisionHistoryNodes)
808   Объявляет — const FXmlNode* ItemNameNode = RevisionHistoryNode->FindChildNode(ItemName);
809   Если (ItemNameNode == nullptr)
811     Переходит к следующей итерации — continue;
814   Объявляет — FString Filename = ItemNameNode->GetContent();
815   Объявляет — FPlasticSourceControlState* InOutStatePtr = InOutStates.FindByPredicate( [&Filename](const FPlasticSourceControlState& State) { return State.LocalFilename == Filename; } );
818   Если (InOutStatePtr == nullptr)
820     Переходит к следующей итерации — continue;
822   Объявляет — FPlasticSourceControlState& InOutState = *InOutStatePtr;
824   Объявляет — const FXmlNode* RevisionsNode = RevisionHistoryNode->FindChildNode(Revisions);
825   Если (RevisionsNode == nullptr)
827     Переходит к следующей итерации — continue;
830   Объявляет — const TArray<FXmlNode*>& RevisionNodes = RevisionsNode->GetChildrenNodes();
831   Если (bInUpdateHistory)
833     Вызывает InOutState.History.Reserve(RevisionNodes.Num())
837   Объявляет — FString NextEntryMovedFrom;
838   Цикл — for (int32 RevisionIndex = RevisionNodes.Num() - 1; RevisionIndex >= 0; RevisionIndex--)
840     Объявляет — const FXmlNode* RevisionNode = RevisionNodes[RevisionIndex];
841     Вызывает check(RevisionNode)
843     Объявляет — const TSharedRef<FPlasticSourceControlRevision, ESPMode::ThreadSafe> SourceControlRevision = MakeShareable(new FPlasticSourceControlRevision);
844     Записывает в SourceControlRevision->State значение &InOutState
845     Записывает в SourceControlRevision->Filename значение Filename
847     Если (const FXmlNode* RevisionTypeNode = RevisionNode->FindChildNode(RevisionType))
853       Если (RevisionTypeNode->GetContent().IsEmpty())
856         Записывает в NextEntryMovedFrom значение FPaths::Combine(WorkspaceRoot, ParseMovedFrom(RevisionNode->FindChildNode(Branch)))
859         Переходит к следующей итерации — continue;
861       Иначе
864         Если (NextEntryMovedFrom.Len() > 0)
867           Записывает в SourceControlRevision->Action значение SourceControlActionMoved
869           Записывает в Filename значение MoveTemp(NextEntryMovedFrom)
871         Иначе
871           Если (RevisionIndex == 0)
873             Записывает в SourceControlRevision->Action значение SourceControlActionAdded
875           Иначе
877             Записывает в SourceControlRevision->Action значение SourceControlActionChanged
882     Если (const FXmlNode* ChangesetNumberNode = RevisionNode->FindChildNode(ChangesetNumber))
884       Объявляет — const FString& Changeset = ChangesetNumberNode->GetContent();
885       Записывает в SourceControlRevision->ChangesetNumber значение FCString::Atoi(*Changeset)
888       Если (!InOutState.RepSpec.IsEmpty() && (InOutState.RepSpec != RootRepSpec))
890         Объявляет — TArray<FString> RepSpecs;
891         Вызывает InOutState.RepSpec.ParseIntoArray(RepSpecs, TEXT("@"))
892         Записывает в SourceControlRevision->Revision значение FString::Printf(TEXT("cs:%s@%s"), *Changeset, *RepSpecs[0])
894       Иначе
896         Записывает в SourceControlRevision->Revision значение FString::Printf(TEXT("cs:%s"), *Changeset)
899     Если (const FXmlNode* CommentNode = RevisionNode->FindChildNode(Comment))
901       Записывает в SourceControlRevision->Description значение DecodeXmlEntities(CommentNode->GetContent())
903     Если (const FXmlNode* OwnerNode = RevisionNode->FindChildNode(Owner))
905       Записывает в SourceControlRevision->UserName значение PlasticSourceControlUtils::UserNameToDisplayName(OwnerNode->GetContent())
907     Если (const FXmlNode* DateNode = RevisionNode->FindChildNode(CreationDate))
909       Объявляет — const FString& DateIso = DateNode->GetContent();
910       Вызывает FDateTime::ParseIso8601(*DateIso, SourceControlRevision->Date)
912     Если (const FXmlNode* BranchNode = RevisionNode->FindChildNode(Branch))
914       Записывает в SourceControlRevision->Branch значение DecodeXmlEntities(BranchNode->GetContent())
916     Если (const FXmlNode* SizeNode = RevisionNode->FindChildNode(Size))
918       Записывает в SourceControlRevision->FileSize значение FCString::Atoi(*SizeNode->GetContent())
925     Если (InOutState.DepotRevisionChangeset < 0)
927       Записывает в InOutState.DepotRevisionChangeset значение SourceControlRevision->ChangesetNumber
933     Если ( (SourceControlRevision->ChangesetNumber > InOutState.DepotRevisionChangeset) && (SourceControlRevision->Branch != CurrentBranch) && (SourceControlRevision->GetRevision() != InOutState.PendingResolveInfo.RemoteRevision))
937       Записывает в InOutState.HeadBranch значение SourceControlRevision->Branch
938       Записывает в InOutState.HeadAction значение SourceControlRevision->Action
939       Записывает в InOutState.HeadChangeList значение SourceControlRevision->ChangesetNumber
940       Записывает в InOutState.HeadUserName значение SourceControlRevision->UserName
941       Записывает в InOutState.HeadModTime значение SourceControlRevision->Date.ToUnixTimestamp()
943     Иначе
943       Если (bInUpdateHistory)
945         Вызывает InOutState.History.Add(SourceControlRevision)
949     Если ((SourceControlRevision->ChangesetNumber == InOutState.DepotRevisionChangeset) && InOutState.HeadUserName.IsEmpty())
951       Записывает в InOutState.HeadUserName значение SourceControlRevision->UserName
954     Если (!bInUpdateHistory)
956       Выходит из ближайшего цикла или switch — break;
961 Возвращает true
```

<a id="sym-153890"></a>

## PlasticSourceControlParsers::ParseHistoryResults::__anona4c16e2a0302

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 816 · function

```
PlasticSourceControlParsers::ParseHistoryResults::__anona4c16e2a0302(const FPlasticSourceControlState& State)
```

Лямбда AST · строки 816–816

```
816 Захват лямбды — [&Filename]
816 Возвращает State.LocalFilename == Filename
```

<a id="sym-153891"></a>

## PlasticSourceControlParsers::ParseHistoryResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 964 · function

```
bool PlasticSourceControlParsers::ParseHistoryResults(const bool bInUpdateHistory,const FString & InXmlFilename,TArray<FPlasticSourceControlState> & InOutStates)
```

AST с фрагментами · строки 964–984

```
966 Объявляет — bool bResult = false;
968 Объявляет — FXmlFile XmlFile;
970 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseHistoryResults::LoadXml)
971 Записывает в bResult значение XmlFile.LoadFile(InXmlFilename)
973 Если (bResult)
975   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseHistoryResults::ParseXml)
976   Записывает в bResult значение ParseHistoryResults(bInUpdateHistory, XmlFile, InOutStates)
978 Иначе
980   Вызывает UE_LOGF(LogSourceControl, Error, "ParseHistoryResults: XML parse error '%ls'", *XmlFile.GetLastError())
983 Возвращает bResult
```

<a id="sym-153892"></a>

## PlasticSourceControlParsers::ParseUpdateResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1000 · function

```
bool PlasticSourceControlParsers::ParseUpdateResults(const FXmlFile & InXmlResult,TArray<FString> & OutFiles)
```

AST · строки 1000–1034

```
1002 Объявляет — static const FString UpdatedItems(TEXT("UpdatedItems"));
1003 Объявляет — static const FString List(TEXT("List"));
1004 Объявляет — static const FString UpdatedItem(TEXT("UpdatedItem"));
1005 Объявляет — static const FString Path(TEXT("Path"));
1007 Объявляет — const FXmlNode* UpdatedItemsNode = InXmlResult.GetRootNode();
1008 Если (UpdatedItemsNode == nullptr || UpdatedItemsNode->GetTag() != UpdatedItems)
1010   Возвращает false
1013 Объявляет — const FXmlNode* ListNode = UpdatedItemsNode->FindChildNode(List);
1014 Если (ListNode == nullptr)
1016   Возвращает false
1019 Объявляет — const TArray<FXmlNode*>& UpdatedItemNodes = ListNode->GetChildrenNodes();
1020 Перебор — for (const FXmlNode* UpdatedItemNode : UpdatedItemNodes)
1022   Если (const FXmlNode* PathNode = UpdatedItemNode->FindChildNode(Path))
1024     Объявляет — FString Filename = PathNode->GetContent();
1025     Вызывает FPaths::NormalizeFilename(Filename)
1026     Если (!OutFiles.Contains(Filename))
1028       Вызывает OutFiles.Add(Filename)
1033 Возвращает true
```

<a id="sym-153893"></a>

## PlasticSourceControlParsers::ParseUpdateResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1036 · function

```
bool PlasticSourceControlParsers::ParseUpdateResults(const FString & InResults,TArray<FString> & OutFiles)
```

AST с фрагментами · строки 1036–1056

```
1038 Объявляет — bool bResult = false;
1040 Объявляет — FXmlFile XmlFile;
1042 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseUpdateResults::LoadXml)
1043 Записывает в bResult значение XmlFile.LoadFile(InResults, EConstructMethod::ConstructFromBuffer)
1045 Если (bResult)
1047   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseUpdateResults::ParseXml)
1048   Записывает в bResult значение ParseUpdateResults(XmlFile, OutFiles)
1050 Иначе
1052   Вызывает UE_LOGF(LogSourceControl, Error, "ParseUpdateResults: XML parse error '%ls'", *XmlFile.GetLastError())
1055 Возвращает bResult
```

<a id="sym-153894"></a>

## PlasticSourceControlParsers::ParseUpdateResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1067 · function

```
bool PlasticSourceControlParsers::ParseUpdateResults(const TArray<FString> & InResults,TArray<FString> & OutFiles)
```

AST · строки 1067–1088

```
1069 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseUpdateResultsString)
1071 Объявляет — static const FString Stage = TEXT("STAGE ");
1072 Объявляет — static const int32 PrefixLen = 3;
1074 Перебор — for (const FString& Result : InResults)
1076   Если (Result.StartsWith(Stage))
1077     Переходит к следующей итерации — continue;
1079   Объявляет — FString Filename = Result.RightChop(PrefixLen);
1080   Вызывает FPaths::NormalizeFilename(Filename)
1081   Если (!OutFiles.Contains(Filename))
1083     Вызывает OutFiles.Add(Filename)
1087 Возвращает true
```

<a id="sym-153895"></a>

## PlasticSourceControlParsers::ParseCheckInResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1092 · function

```
FText PlasticSourceControlParsers::ParseCheckInResults(const TArray<FString> & InResults)
```

AST · строки 1092–1116

```
1094 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseCheckInResults)
1096 Если (InResults.Num() > 0)
1098   Объявляет — static const FString ChangesetPrefix(TEXT("Created changeset "));
1099   Если (InResults.Last().StartsWith(ChangesetPrefix))
1101     Объявляет — FString ChangesetString;
1102     Объявляет — static const FString BranchPrefix(TEXT("@br:"));
1103     Объявляет — const int32 BranchIndex = InResults.Last().Find(BranchPrefix, ESearchCase::CaseSensitive);
1104     Если (BranchIndex > INDEX_NONE)
1106       Записывает в ChangesetString значение InResults.Last().Mid(ChangesetPrefix.Len(), BranchIndex - ChangesetPrefix.Len())
1108     Возвращает FText::Format(NSLOCTEXT("PlasticSourceControl", "SubmitMessage", "Submitted changeset {0}"), FText::FromString(ChangesetString))
1110   Иначе
1112     Возвращает FText::FromString(InResults.Last())
1115 Возвращает FText()
```

<a id="sym-153896"></a>

## PlasticSourceControlParsers::ParseChangelistsResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1153 · function

```
bool PlasticSourceControlParsers::ParseChangelistsResults(const FXmlFile & InXmlResult,TArray<FPlasticSourceControlChangelistState> & OutChangelistsStates,TArray<TArray<FPlasticSourceControlState>> & OutCLFilesStates)
```

AST · строки 1153–1256

```
1155 Объявляет — static const FString StatusOutput(TEXT("StatusOutput"));
1156 Объявляет — static const FString WkConfigType(TEXT("WkConfigType"));
1157 Объявляет — static const FString WkConfigName(TEXT("WkConfigName"));
1158 Объявляет — static const FString Changelists(TEXT("Changelists"));
1159 Объявляет — static const FString Changelist(TEXT("Changelist"));
1160 Объявляет — static const FString Name(TEXT("Name"));
1161 Объявляет — static const FString Description(TEXT("Description"));
1162 Объявляет — static const FString Changes(TEXT("Changes"));
1163 Объявляет — static const FString Change(TEXT("Change"));
1164 Объявляет — static const FString Type(TEXT("Type"));
1165 Объявляет — static const FString Path(TEXT("Path"));
1166 Объявляет — static const FString OldPath(TEXT("OldPath"));
1168 Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
1169 Объявляет — const FString& WorkspaceRoot = Provider.GetPathToWorkspaceRoot();
1170 Объявляет — const bool bUsesCheckedOutChanged = Provider.GetPlasticScmVersion() >= PlasticSourceControlVersions::StatusIsCheckedOutChanged;
1172 Объявляет — const FXmlNode* StatusOutputNode = InXmlResult.GetRootNode();
1173 Если (StatusOutputNode == nullptr || StatusOutputNode->GetTag() != StatusOutput)
1175   Возвращает false
1178 Объявляет — const FXmlNode* ChangelistsNode = StatusOutputNode->FindChildNode(Changelists);
1179 Если (ChangelistsNode)
1181   Объявляет — const TArray<FXmlNode*>& ChangelistNodes = ChangelistsNode->GetChildrenNodes();
1182   Вызывает OutCLFilesStates.SetNum(ChangelistNodes.Num())
1183   Цикл — for (int32 ChangelistIndex = 0; ChangelistIndex < ChangelistNodes.Num(); ChangelistIndex++)
1185     Объявляет — const FXmlNode* ChangelistNode = ChangelistNodes[ChangelistIndex];
1186     Вызывает check(ChangelistNode)
1187     Объявляет — const FXmlNode* NameNode = ChangelistNode->FindChildNode(Name);
1188     Объявляет — const FXmlNode* DescriptionNode = ChangelistNode->FindChildNode(Description);
1189     Объявляет — const FXmlNode* ChangesNode = ChangelistNode->FindChildNode(Changes);
1190     Если (NameNode == nullptr || DescriptionNode == nullptr || ChangesNode == nullptr)
1192       Переходит к следующей итерации — continue;
1195     Объявляет — FString NameTemp = DecodeXmlEntities(NameNode->GetContent());
1196     Объявляет — FPlasticSourceControlChangelist ChangelistTemp(MoveTemp(NameTemp), true);
1197     Объявляет — FString DescriptionTemp = ChangelistTemp.IsDefault() ? FString() : DecodeXmlEntities(DescriptionNode->GetContent());
1198     Объявляет — FPlasticSourceControlChangelistState ChangelistState(MoveTemp(ChangelistTemp), MoveTemp(DescriptionTemp));
1200     Объявляет — const TArray<FXmlNode*>& ChangeNodes = ChangesNode->GetChildrenNodes();
1201     Перебор — for (const FXmlNode* ChangeNode : ChangeNodes)
1203       Вызывает check(ChangeNode)
1204       Объявляет — const FXmlNode* PathNode = ChangeNode->FindChildNode(Path);
1205       Если (PathNode == nullptr)
1207         Переходит к следующей итерации — continue;
1210       Объявляет — FPlasticSourceControlState FileState(FPaths::ConvertRelativePathToFull(WorkspaceRoot, PathNode->GetContent()));
1211       Записывает в FileState.Changelist значение ChangelistState.Changelist
1212       Если (const FXmlNode* TypeNode = ChangeNode->FindChildNode(Type))
1214         Записывает в FileState.WorkspaceState значение StateFromStatus(TypeNode->GetContent(), bUsesCheckedOutChanged)
1217       Если (FileState.WorkspaceState == EWorkspaceState::Moved)
1219         Если (const FXmlNode* OldPathNode = ChangeNode->FindChildNode(OldPath))
1221           Записывает в FileState.MovedFrom значение FPaths::ConvertRelativePathToFull(WorkspaceRoot, OldPathNode->GetContent())
1226       Если (FPlasticSourceControlState* ExistingState = OutCLFilesStates[ChangelistIndex].FindByPredicate( [&FileState](const FPlasticSourceControlState& InState) { return InState.GetFilename().Equals(FileState.GetFilename()); }))
1232         Записывает в ExistingState->WorkspaceState значение FileState.WorkspaceState
1233         Записывает в ExistingState->MovedFrom значение FileState.MovedFrom
1235       Иначе
1237         Вызывает OutCLFilesStates[ChangelistIndex].Add(MoveTemp(FileState))
1241     Вызывает OutChangelistsStates.Add(ChangelistState)
1245 Если (!OutChangelistsStates.FindByPredicate( [](const FPlasticSourceControlChangelistState& CLState) { return CLState.Changelist.IsDefault(); } ))
1250   Объявляет — FPlasticSourceControlChangelistState DefaultChangelistState(FPlasticSourceControlChangelist::DefaultChangelist);
1251   Вызывает OutChangelistsStates.Insert(DefaultChangelistState, 0)
1252   Вызывает OutCLFilesStates.Insert(TArray<FPlasticSourceControlState>(), 0)
1255 Возвращает true
```

<a id="sym-153897"></a>

## PlasticSourceControlParsers::ParseChangelistsResults::__anona4c16e2a0402

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1228 · function

```
PlasticSourceControlParsers::ParseChangelistsResults::__anona4c16e2a0402(const FPlasticSourceControlState& InState)
```

Лямбда AST · строки 1228–1230

```
1227 Захват лямбды — [&FileState]
1229 Возвращает InState.GetFilename().Equals(FileState.GetFilename())
```

<a id="sym-153898"></a>

## PlasticSourceControlParsers::ParseChangelistsResults::__anona4c16e2a0502

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1246 · function

```
PlasticSourceControlParsers::ParseChangelistsResults::__anona4c16e2a0502(const FPlasticSourceControlChangelistState& CLState)
```

Лямбда AST · строки 1246–1246

```
1246 Захват лямбды — []
1246 Возвращает CLState.Changelist.IsDefault()
```

<a id="sym-153899"></a>

## PlasticSourceControlParsers::ParseChangelistsResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1258 · function

```
bool PlasticSourceControlParsers::ParseChangelistsResults(const FString & InXmlFilename,TArray<FPlasticSourceControlChangelistState> & OutChangelistsStates,TArray<TArray<FPlasticSourceControlState>> & OutCLFilesStates)
```

AST с фрагментами · строки 1258–1278

```
1260 Объявляет — bool bResult = false;
1262 Объявляет — FXmlFile XmlFile;
1264 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseChangelistsResults::LoadXml)
1265 Записывает в bResult значение XmlFile.LoadFile(InXmlFilename)
1267 Если (bResult)
1269   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseChangelistsResults::ParseXml)
1270   Записывает в bResult значение ParseChangelistsResults(XmlFile, OutChangelistsStates, OutCLFilesStates)
1272 Иначе
1274   Вызывает UE_LOGF(LogSourceControl, Error, "ParseChangelistsResults: XML parse error '%ls'", *XmlFile.GetLastError())
1277 Возвращает bResult
```

<a id="sym-153900"></a>

## PlasticSourceControlParsers::ParseShelveFileStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1281 · function

```
EWorkspaceState PlasticSourceControlParsers::ParseShelveFileStatus(const TCHAR InFileStatus)
```

AST · строки 1281–1304

```
1283 Если (InFileStatus == 'A')
1285   Возвращает EWorkspaceState::Added
1287 Иначе
1287   Если (InFileStatus == 'D')
1289     Возвращает EWorkspaceState::Deleted
1291   Иначе
1291     Если (InFileStatus == 'C')
1293       Возвращает EWorkspaceState::CheckedOutChanged
1295     Иначе
1295       Если (InFileStatus == 'M')
1297         Возвращает EWorkspaceState::Moved
1299       Иначе
1301         Вызывает UE_LOGF(LogSourceControl, Warning, "Unknown file status '%c'", InFileStatus)
1302         Возвращает EWorkspaceState::Unknown
```

<a id="sym-153901"></a>

## PlasticSourceControlParsers::ParseShelveDiffResult

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1316 · function

```
bool PlasticSourceControlParsers::ParseShelveDiffResult(const FString InWorkspaceRoot,TArray<FString> && InResults,FPlasticSourceControlChangelistState & InOutChangelistsState)
```

AST · строки 1316–1353

```
1318 Объявляет — bool bResult = true;
1320 Вызывает InOutChangelistsState.ShelvedFiles.Reset(InResults.Num())
1321 Перебор — for (FString& Result : InResults)
1323   Объявляет — EWorkspaceState ShelveState = ParseShelveFileStatus(Result[0]);
1326   Вызывает Result.MidInline(3, Result.Len() - 4, EAllowShrinking::No)
1328   Объявляет — FString MovedFrom;
1329   Если (ShelveState == EWorkspaceState::Moved)
1332     Объявляет — int32 RenameIndex;
1333     Если (Result.FindLastChar(TEXT('"'), RenameIndex))
1335       Записывает в MovedFrom значение Result.Left(RenameIndex - 2)
1336       Записывает в MovedFrom значение FPaths::ConvertRelativePathToFull(InWorkspaceRoot, MovedFrom)
1337       Вызывает Result.RightChopInline(RenameIndex + 1)
1341   Если (ShelveState != EWorkspaceState::Unknown && !Result.IsEmpty())
1343     Объявляет — FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(InWorkspaceRoot, MoveTemp(Result));
1344     Вызывает PlasticSourceControlUtils::AddShelvedFileToChangelist(InOutChangelistsState, MoveTemp(AbsoluteFilename), ShelveState, MoveTemp(MovedFrom))
1346   Иначе
1348     Записывает в bResult значение false
1352 Возвращает bResult
```

<a id="sym-153902"></a>

## PlasticSourceControlParsers::ParseShelvesResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1378 · function

```
bool PlasticSourceControlParsers::ParseShelvesResults(const FXmlFile & InXmlResult,TArray<FPlasticSourceControlChangelistState> & InOutChangelistsStates)
```

AST · строки 1378–1425

```
1380 Объявляет — static const FString PlasticQuery(TEXT("PLASTICQUERY"));
1381 Объявляет — static const FString Shelve(TEXT("SHELVE"));
1382 Объявляет — static const FString ShelveId(TEXT("SHELVEID"));
1383 Объявляет — static const FString Date(TEXT("DATE"));
1384 Объявляет — static const FString Comment(TEXT("COMMENT"));
1386 Объявляет — const FXmlNode* PlasticQueryNode = InXmlResult.GetRootNode();
1387 Если (PlasticQueryNode == nullptr || PlasticQueryNode->GetTag() != PlasticQuery)
1389   Возвращает false
1392 Объявляет — const TArray<FXmlNode*>& ShelvesNodes = PlasticQueryNode->GetChildrenNodes();
1393 Перебор — for (const FXmlNode* ShelveNode : ShelvesNodes)
1395   Вызывает check(ShelveNode)
1396   Объявляет — const FXmlNode* ShelveIdNode = ShelveNode->FindChildNode(ShelveId);
1397   Объявляет — const FXmlNode* CommentNode = ShelveNode->FindChildNode(Comment);
1398   Если (ShelveIdNode == nullptr || CommentNode == nullptr)
1400     Переходит к следующей итерации — continue;
1403   Объявляет — const FString& ShelveIdString = ShelveIdNode->GetContent();
1404   Объявляет — const FString& CommentString = DecodeXmlEntities(CommentNode->GetContent());
1407   Перебор — for (FPlasticSourceControlChangelistState& ChangelistState : InOutChangelistsStates)
1409     Объявляет — FPlasticSourceControlChangelistRef Changelist = StaticCastSharedRef<FPlasticSourceControlChangelist>(ChangelistState.GetChangelist());
1410     Объявляет — const FString ChangelistPrefix = FString::Printf(TEXT("Changelist%s: "), *Changelist->GetName());
1411     Если (CommentString.StartsWith(ChangelistPrefix))
1413       Записывает в ChangelistState.ShelveId значение FCString::Atoi(*ShelveIdString)
1415       Если (const FXmlNode* DateNode = ShelveNode->FindChildNode(Date))
1417         Объявляет — const FString& DateIso = DateNode->GetContent();
1418         Вызывает FDateTime::ParseIso8601(*DateIso, ChangelistState.ShelveDate)
1424 Возвращает true
```

<a id="sym-153903"></a>

## PlasticSourceControlParsers::ParseShelvesResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1428 · function

```
bool PlasticSourceControlParsers::ParseShelvesResults(const FString & InResults,TArray<FPlasticSourceControlChangelistState> & InOutChangelistsStates)
```

AST с фрагментами · строки 1428–1448

```
1430 Объявляет — bool bResult = false;
1432 Объявляет — FXmlFile XmlFile;
1434 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseShelvesResults::LoadXml)
1435 Записывает в bResult значение XmlFile.LoadFile(InResults, EConstructMethod::ConstructFromBuffer)
1437 Если (bResult)
1439   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseShelvesResults::ParseXml)
1440   Записывает в bResult значение ParseShelvesResults(XmlFile, InOutChangelistsStates)
1442 Иначе
1444   Вызывает UE_LOGF(LogSourceControl, Error, "ParseShelvesResults: XML parse error '%ls'", *XmlFile.GetLastError())
1447 Возвращает bResult
```

<a id="sym-153904"></a>

## PlasticSourceControlParsers::ParseShelveDiffResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1459 · function

```
bool PlasticSourceControlParsers::ParseShelveDiffResults(const FString InWorkspaceRoot,TArray<FString> && InResults,TArray<FPlasticSourceControlRevision> & OutBaseRevisions)
```

AST · строки 1459–1507

```
1461 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseShelveDiffResults)
1463 Объявляет — bool bResult = true;
1465 Вызывает OutBaseRevisions.Reset(InResults.Num())
1466 Перебор — for (FString& InResult : InResults)
1468   Объявляет — TArray<FString> ResultElements;
1469   Вызывает ResultElements.Reserve(3)
1470   Вызывает InResult.ParseIntoArray(ResultElements, FILE_STATUS_SEPARATOR, false)
1471   Если (ResultElements.Num() == 3 && ResultElements[0].Len() == 1)
1473     Объявляет — EWorkspaceState ShelveState = ParseShelveFileStatus(ResultElements[0][0]);
1474     Объявляет — const int32 BaseRevisionId = FCString::Atoi(*ResultElements[1]);
1476     Объявляет — FString File = MoveTemp(ResultElements[2]);
1477     Вызывает File.MidInline(1, File.Len() - 2, EAllowShrinking::No)
1478     Объявляет — FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(InWorkspaceRoot, File);
1480     Если (ShelveState == EWorkspaceState::Moved)
1483       Если (FPlasticSourceControlRevision* ExistingShelveRevision = OutBaseRevisions.FindByPredicate( [&AbsoluteFilename](const FPlasticSourceControlRevision& State) { return State.GetFilename().Equals(AbsoluteFilename); }))
1489         Записывает в ExistingShelveRevision->Action значение SourceControlActionMoved
1490         Переходит к следующей итерации — continue;
1494     Объявляет — FPlasticSourceControlRevision SourceControlRevision;
1495     Записывает в SourceControlRevision.Filename значение MoveTemp(AbsoluteFilename)
1496     Записывает в SourceControlRevision.Action значение FileStateToAction(ShelveState)
1497     Записывает в SourceControlRevision.RevisionId значение BaseRevisionId
1498     Вызывает OutBaseRevisions.Add(MoveTemp(SourceControlRevision))
1500   Иначе
1502     Записывает в bResult значение false
1506 Возвращает bResult
```

<a id="sym-153905"></a>

## PlasticSourceControlParsers::ParseShelveDiffResults::__anona4c16e2a0602

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1485 · function

```
PlasticSourceControlParsers::ParseShelveDiffResults::__anona4c16e2a0602(const FPlasticSourceControlRevision& State)
```

Лямбда AST · строки 1485–1487

```
1484 Захват лямбды — [&AbsoluteFilename]
1486 Возвращает State.GetFilename().Equals(AbsoluteFilename)
```

<a id="sym-153906"></a>

## PlasticSourceControlParsers::ParseShelvesResult

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1530 · function

```
bool PlasticSourceControlParsers::ParseShelvesResult(const FXmlFile & InXmlResult,int32 & OutShelveId,FString & OutComment,FDateTime & OutDate,FString & OutOwner)
```

AST · строки 1530–1568

```
1532 Объявляет — static const FString PlasticQuery(TEXT("PLASTICQUERY"));
1533 Объявляет — static const FString Shelve(TEXT("SHELVE"));
1534 Объявляет — static const FString ShelveId(TEXT("SHELVEID"));
1535 Объявляет — static const FString Comment(TEXT("COMMENT"));
1536 Объявляет — static const FString Date(TEXT("DATE"));
1538 Объявляет — const FXmlNode* PlasticQueryNode = InXmlResult.GetRootNode();
1539 Если (PlasticQueryNode == nullptr || PlasticQueryNode->GetTag() != PlasticQuery)
1541   Возвращает false
1544 Объявляет — const TArray<FXmlNode*>& ShelvesNodes = PlasticQueryNode->GetChildrenNodes();
1545 Если (ShelvesNodes.Num() < 1)
1547   Возвращает false
1550 Если (const FXmlNode* ShelveNode = ShelvesNodes[0])
1552   Вызывает check(ShelveNode)
1553   Если (const FXmlNode* ShelveIdNode = ShelveNode->FindChildNode(ShelveId))
1555     Записывает в OutShelveId значение FCString::Atoi(*ShelveIdNode->GetContent())
1557   Если (const FXmlNode* CommentNode = ShelveNode->FindChildNode(Comment))
1559     Записывает в OutComment значение DecodeXmlEntities(CommentNode->GetContent())
1561   Если (const FXmlNode* DateNode = ShelveNode->FindChildNode(Date))
1563     Вызывает FDateTime::ParseIso8601(*DateNode->GetContent(), OutDate)
1567 Возвращает true
```

<a id="sym-153907"></a>

## PlasticSourceControlParsers::ParseShelvesResult

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1570 · function

```
bool PlasticSourceControlParsers::ParseShelvesResult(const FString & InResults,FString & OutComment,FDateTime & OutDate,FString & OutOwner)
```

AST с фрагментами · строки 1570–1591

```
1572 Объявляет — bool bResult = false;
1574 Объявляет — FXmlFile XmlFile;
1576 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseShelvesResult::LoadXml)
1577 Записывает в bResult значение XmlFile.LoadFile(InResults, EConstructMethod::ConstructFromBuffer)
1579 Если (bResult)
1581   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseShelvesResult::ParseXml)
1582   Объявляет — int32 ShelveId;
1583   Записывает в bResult значение PlasticSourceControlParsers::ParseShelvesResult(XmlFile, ShelveId, OutComment, OutDate, OutOwner)
1585 Иначе
1587   Вызывает UE_LOGF(LogSourceControl, Error, "ParseShelvesResult: XML parse error '%ls'", *XmlFile.GetLastError())
1590 Возвращает bResult
```

<a id="sym-153908"></a>

## PlasticSourceControlParsers::ParseChangesetesResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1617 · function

```
bool PlasticSourceControlParsers::ParseChangesetesResults(const FXmlFile & InXmlResult,TArray<FPlasticSourceControlChangesetRef> & OutChangesets)
```

AST · строки 1617–1670

```
1619 Объявляет — static const FString PlasticQuery(TEXT("PLASTICQUERY"));
1620 Объявляет — static const FString ChangesetId(TEXT("CHANGESETID"));
1621 Объявляет — static const FString Branch(TEXT("BRANCH"));
1622 Объявляет — static const FString Comment(TEXT("COMMENT"));
1623 Объявляет — static const FString Owner(TEXT("OWNER"));
1624 Объявляет — static const FString Date(TEXT("DATE"));
1626 Объявляет — const FXmlNode* PlasticQueryNode = InXmlResult.GetRootNode();
1627 Если (PlasticQueryNode == nullptr || PlasticQueryNode->GetTag() != PlasticQuery)
1629   Возвращает false
1632 Объявляет — const TArray<FXmlNode*>& ChangesetsNodes = PlasticQueryNode->GetChildrenNodes();
1633 Вызывает OutChangesets.Reserve(ChangesetsNodes.Num())
1634 Перебор — for (const FXmlNode* ChangesetNode : ChangesetsNodes)
1636   Вызывает check(ChangesetNode)
1637   Объявляет — const FXmlNode* ChangesetIdNode = ChangesetNode->FindChildNode(ChangesetId);
1638   Если (ChangesetIdNode == nullptr)
1640     Переходит к следующей итерации — continue;
1643   Объявляет — FPlasticSourceControlChangesetRef ChangesetRef = MakeShareable(new FPlasticSourceControlChangeset());
1645   Записывает в ChangesetRef->ChangesetId значение FCString::Atoi(*ChangesetIdNode->GetContent())
1647   Если (const FXmlNode* CommentNode = ChangesetNode->FindChildNode(Comment))
1649     Записывает в ChangesetRef->Comment значение DecodeXmlEntities(CommentNode->GetContent())
1651   Если (const FXmlNode* BranchNode = ChangesetNode->FindChildNode(Branch))
1653     Записывает в ChangesetRef->Branch значение DecodeXmlEntities(BranchNode->GetContent())
1655   Если (const FXmlNode* OwnerNode = ChangesetNode->FindChildNode(Owner))
1658     Записывает в ChangesetRef->CreatedBy значение OwnerNode->GetContent()
1660   Если (const FXmlNode* DateNode = ChangesetNode->FindChildNode(Date))
1662     Объявляет — const FString& DateIso = DateNode->GetContent();
1663     Вызывает FDateTime::ParseIso8601(*DateIso, ChangesetRef->Date)
1666   Вызывает OutChangesets.Add(MoveTemp(ChangesetRef))
1669 Возвращает true
```

<a id="sym-153909"></a>

## PlasticSourceControlParsers::ParseChangesetsResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1672 · function

```
bool PlasticSourceControlParsers::ParseChangesetsResults(const FString & InXmlFilename,TArray<FPlasticSourceControlChangesetRef> & OutChangesets)
```

AST с фрагментами · строки 1672–1692

```
1674 Объявляет — bool bResult = false;
1676 Объявляет — FXmlFile XmlFile;
1678 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseChangesetesResults::LoadXml)
1679 Записывает в bResult значение XmlFile.LoadFile(InXmlFilename)
1681 Если (bResult)
1683   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseChangesetesResults::ParseXml)
1684   Записывает в bResult значение ParseChangesetesResults(XmlFile, OutChangesets)
1686 Иначе
1688   Вызывает UE_LOGF(LogSourceControl, Error, "ParseChangesetesResults: XML parse error '%ls'", *XmlFile.GetLastError())
1691 Возвращает bResult
```

<a id="sym-153910"></a>

## PlasticSourceControlParsers::StateFromType

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1698 · function

```
EWorkspaceState PlasticSourceControlParsers::StateFromType(const FString & InChangeType)
```

AST · строки 1698–1723

```
1700 Объявляет — static const FString Added(TEXT("Added"));
1701 Объявляет — static const FString Changed(TEXT("Changed"));
1702 Объявляет — static const FString Deleted(TEXT("Deleted"));
1703 Объявляет — static const FString Moved(TEXT("Moved"));
1705 Если (InChangeType.Equals(Changed))
1707   Возвращает EWorkspaceState::CheckedOutChanged
1709 Иначе
1709   Если (InChangeType.Equals(Added))
1711     Возвращает EWorkspaceState::Added
1713   Иначе
1713     Если (InChangeType.Equals(Moved))
1715       Возвращает EWorkspaceState::Moved
1717     Иначе
1717       Если (InChangeType.Equals(Deleted))
1719         Возвращает EWorkspaceState::Deleted
1722 Возвращает EWorkspaceState::Unknown
```

<a id="sym-153911"></a>

## PlasticSourceControlParsers::ParseChangesInChangeset

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1753 · function

```
void PlasticSourceControlParsers::ParseChangesInChangeset(const FXmlNode * InChangesetNode,const FPlasticSourceControlChangesetRef & InChangeset,TArray<FPlasticSourceControlStateRef> & OutFiles)
```

AST · строки 1753–1822

```
1755 Объявляет — static const FString Changes(TEXT("Changes"));
1756 Объявляет — static const FString Item(TEXT("Item"));
1757 Объявляет — static const FString Type(TEXT("Type"));
1758 Объявляет — static const FString SrcCmPath(TEXT("SrcCmPath"));
1759 Объявляет — static const FString DstCmPath(TEXT("DstCmPath"));
1761 Объявляет — const FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
1762 Объявляет — const FString RootRepSpec = FString::Printf(TEXT("%s@%s"), *Provider.GetRepositoryName(), *Provider.GetServerUrl());
1764 Если (const FXmlNode* ChangesNode = InChangesetNode->FindChildNode(Changes))
1766   Объявляет — const TArray<FXmlNode*>& ItemNodes = ChangesNode->GetChildrenNodes();
1767   Вызывает OutFiles.Reserve(ItemNodes.Num())
1768   Перебор — for (const FXmlNode* ItemNode : ItemNodes)
1770     Вызывает check(ItemNode)
1772     Объявляет — const FXmlNode* PathNode = ItemNode->FindChildNode(DstCmPath);
1773     Объявляет — const FXmlNode* TypeNode = ItemNode->FindChildNode(Type);
1774     Если ((PathNode == nullptr) || (TypeNode == nullptr))
1776       Переходит к следующей итерации — continue;
1780     Объявляет — FString FileName = PathNode->GetContent().RightChop(1);
1781     Объявляет — const EWorkspaceState WorkspaceState = StateFromType(TypeNode->GetContent());
1782     Объявляет — FPlasticSourceControlStateRef State = MakeShareable(new FPlasticSourceControlState(MoveTemp(FileName), WorkspaceState));
1783     Записывает в State->RepSpec значение RootRepSpec
1785     Если (WorkspaceState == EWorkspaceState::Moved)
1787       Если (const FXmlNode* SrcNode = ItemNode->FindChildNode(SrcCmPath))
1789         Записывает в State->MovedFrom значение SrcNode->GetContent().RightChop(1)
1794     Если ((WorkspaceState != EWorkspaceState::Deleted) && (State->History.Num() == 0))
1796       Объявляет — const TSharedRef<FPlasticSourceControlRevision, ESPMode::ThreadSafe> SourceControlRevision = MakeShareable(new FPlasticSourceControlRevision);
1797       Записывает в SourceControlRevision->State значение &State.Get()
1798       Записывает в SourceControlRevision->Filename значение State->GetFilename()
1799       Записывает в SourceControlRevision->Revision значение FString::Printf(TEXT("cs:%d"), InChangeset->ChangesetId)
1800       Записывает в SourceControlRevision->ChangesetNumber значение InChangeset->ChangesetId
1801       Записывает в SourceControlRevision->Date значение InChangeset->Date
1803       Вызывает State->History.Add(SourceControlRevision)
1807     Если (FPlasticSourceControlStateRef* ExistingState = OutFiles.FindByPredicate( [&State](const TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe>& InState) { return InState->GetFilename().Equals(State->GetFilename()); }))
1813       Записывает в (*ExistingState)->WorkspaceState значение State->WorkspaceState
1814       Записывает в (*ExistingState)->MovedFrom значение State->MovedFrom
1816     Иначе
1818       Вызывает OutFiles.Add(MoveTemp(State))
```

<a id="sym-153912"></a>

## PlasticSourceControlParsers::ParseChangesInChangeset::__anona4c16e2a0702

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1809 · function

```
PlasticSourceControlParsers::ParseChangesInChangeset::__anona4c16e2a0702(const TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe>& InState)
```

Лямбда AST · строки 1809–1811

```
1808 Захват лямбды — [&State]
1810 Возвращает InState->GetFilename().Equals(State->GetFilename())
```

<a id="sym-153913"></a>

## PlasticSourceControlParsers::ParseLogResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1857 · function

```
bool PlasticSourceControlParsers::ParseLogResults(const FXmlFile & InXmlResult,const FPlasticSourceControlChangesetRef & InChangeset,TArray<FPlasticSourceControlStateRef> & OutFiles)
```

AST · строки 1857–1889

```
1859 Объявляет — static const FString LogList(TEXT("LogList"));
1860 Объявляет — static const FString ChangesetId(TEXT("ChangesetId"));
1861 Объявляет — static const FString Branch(TEXT("Branch"));
1862 Объявляет — static const FString Comment(TEXT("Comment"));
1863 Объявляет — static const FString Owner(TEXT("Owner"));
1864 Объявляет — static const FString Date(TEXT("Date"));
1866 Объявляет — const FXmlNode* LogListNode = InXmlResult.GetRootNode();
1867 Если (LogListNode == nullptr || LogListNode->GetTag() != LogList)
1869   Возвращает false
1872 Объявляет — const TArray<FXmlNode*>& ChangesetsNodes = LogListNode->GetChildrenNodes();
1873 Если (ChangesetsNodes.Num() != 1 || ChangesetsNodes[0] == nullptr)
1875   Возвращает false
1878 Объявляет — FXmlNode* ChangesetNode = ChangesetsNodes[0];
1879 Объявляет — const FXmlNode* ChangesetIdNode = ChangesetNode->FindChildNode(ChangesetId);
1880 Если (ChangesetIdNode == nullptr || InChangeset->ChangesetId != FCString::Atoi(*ChangesetIdNode->GetContent()))
1882   Возвращает false
1886 Вызывает ParseChangesInChangeset(ChangesetNode, InChangeset, OutFiles)
1888 Возвращает true
```

<a id="sym-153914"></a>

## PlasticSourceControlParsers::ParseLogResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1891 · function

```
bool PlasticSourceControlParsers::ParseLogResults(const FString & InXmlFilename,const FPlasticSourceControlChangesetRef & InChangeset,TArray<FPlasticSourceControlStateRef> & OutFiles)
```

AST с фрагментами · строки 1891–1911

```
1893 Объявляет — bool bResult = false;
1895 Объявляет — FXmlFile XmlFile;
1897 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseLogResults::LoadXml)
1898 Записывает в bResult значение XmlFile.LoadFile(InXmlFilename)
1900 Если (bResult)
1902   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseLogResults::ParseXml)
1903   Записывает в bResult значение ParseLogResults(XmlFile, InChangeset, OutFiles)
1905 Иначе
1907   Вызывает UE_LOGF(LogSourceControl, Error, "ParseLogResults: XML parse error '%ls'", *XmlFile.GetLastError())
1910 Возвращает bResult
```

<a id="sym-153915"></a>

## PlasticSourceControlParsers::ParseBranchesResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1936 · function

```
bool PlasticSourceControlParsers::ParseBranchesResults(const FXmlFile & InXmlResult,TArray<FPlasticSourceControlBranchRef> & OutBranches)
```

AST · строки 1936–1994

```
1938 Объявляет — static const FString PlasticQuery(TEXT("PLASTICQUERY"));
1939 Объявляет — static const FString Branch(TEXT("BRANCH"));
1940 Объявляет — static const FString Comment(TEXT("COMMENT"));
1941 Объявляет — static const FString Date(TEXT("DATE"));
1942 Объявляет — static const FString Owner(TEXT("OWNER"));
1943 Объявляет — static const FString Name(TEXT("NAME"));
1944 Объявляет — static const FString RepName(TEXT("REPNAME"));
1945 Объявляет — static const FString RepServer(TEXT("REPSERVER"));
1947 Объявляет — const FXmlNode* PlasticQueryNode = InXmlResult.GetRootNode();
1948 Если (PlasticQueryNode == nullptr || PlasticQueryNode->GetTag() != PlasticQuery)
1950   Возвращает false
1953 Объявляет — const TArray<FXmlNode*>& BranchesNodes = PlasticQueryNode->GetChildrenNodes();
1954 Вызывает OutBranches.Reserve(BranchesNodes.Num())
1955 Перебор — for (const FXmlNode* BranchNode : BranchesNodes)
1957   Вызывает check(BranchNode)
1958   Объявляет — const FXmlNode* NameNode = BranchNode->FindChildNode(Name);
1959   Если (NameNode == nullptr)
1961     Переходит к следующей итерации — continue;
1964   Объявляет — FPlasticSourceControlBranchRef BranchRef = MakeShareable(new FPlasticSourceControlBranch());
1966   Записывает в BranchRef->Name значение DecodeXmlEntities(NameNode->GetContent())
1968   Если (const FXmlNode* CommentNode = BranchNode->FindChildNode(Comment))
1970     Записывает в BranchRef->Comment значение DecodeXmlEntities(CommentNode->GetContent())
1972   Если (const FXmlNode* DateNode = BranchNode->FindChildNode(Date))
1974     Объявляет — const FString& DateIso = DateNode->GetContent();
1975     Вызывает FDateTime::ParseIso8601(*DateIso, BranchRef->Date)
1977   Если (const FXmlNode* OwnerNode = BranchNode->FindChildNode(Owner))
1980     Записывает в BranchRef->CreatedBy значение OwnerNode->GetContent()
1982   Если (const FXmlNode* RepNameNode = BranchNode->FindChildNode(RepName))
1984     Если (const FXmlNode* RepServerNode = BranchNode->FindChildNode(RepServer))
1986       Записывает в BranchRef->Repository значение RepNameNode->GetContent() + TEXT("@") + RepServerNode->GetContent()
1990   Вызывает OutBranches.Add(MoveTemp(BranchRef))
1993 Возвращает true
```

<a id="sym-153916"></a>

## PlasticSourceControlParsers::ParseBranchesResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 1996 · function

```
bool PlasticSourceControlParsers::ParseBranchesResults(const FString & InXmlFilename,TArray<FPlasticSourceControlBranchRef> & OutBranches)
```

AST с фрагментами · строки 1996–2016

```
1998 Объявляет — bool bResult = false;
2000 Объявляет — FXmlFile XmlFile;
2002 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseBranchesResults::LoadXml)
2003 Записывает в bResult значение XmlFile.LoadFile(InXmlFilename)
2005 Если (bResult)
2007   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseBranchesResults::ParseXml)
2008   Записывает в bResult значение ParseBranchesResults(XmlFile, OutBranches)
2010 Иначе
2012   Вызывает UE_LOGF(LogSourceControl, Error, "ParseBranchesResults: XML parse error '%ls'", *XmlFile.GetLastError())
2015 Возвращает bResult
```

<a id="sym-153917"></a>

## PlasticSourceControlParsers::ParseMergeResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 2040 · function

```
bool PlasticSourceControlParsers::ParseMergeResults(const FXmlFile & InXmlResult,TArray<FString> & OutFiles)
```

AST · строки 2040–2082

```
2042 Объявляет — static const FString Merge(TEXT("Merge"));
2043 Объявляет — static const FString Added(TEXT("Added"));
2044 Объявляет — static const FString Deleted(TEXT("Deleted"));
2045 Объявляет — static const FString Changed(TEXT("Changed"));
2046 Объявляет — static const FString Moved(TEXT("Moved"));
2047 Объявляет — static const TArray<FString> MergeTypes({ Added, Deleted, Changed, Moved });
2048 Объявляет — static const FString MergedItem(TEXT("MergeItem"));
2049 Объявляет — static const FString Path(TEXT("Path"));
2050 Объявляет — static const FString DstPath(TEXT("DstPath"));
2052 Объявляет — const FString WorkspaceRoot = FPlasticSourceControlModule::Get().GetProvider().GetPathToWorkspaceRoot().LeftChop(1);
2054 Объявляет — const FXmlNode* MergeNode = InXmlResult.GetRootNode();
2055 Если (MergeNode == nullptr || MergeNode->GetTag() != Merge)
2057   Возвращает false
2060 Перебор — for (const FString& MergeType : MergeTypes)
2062   Если (const FXmlNode* MergeTypeNode = MergeNode->FindChildNode(MergeType))
2064     Объявляет — const TArray<FXmlNode*>& MergeItemNodes = MergeTypeNode->GetChildrenNodes();
2065     Перебор — for (const FXmlNode* MergeItemNode : MergeItemNodes)
2067       Объявляет — const FString PathName = MergeType == Moved ? DstPath : Path;
2068       Если (const FXmlNode* PathNode = MergeItemNode->FindChildNode(PathName))
2070         Объявляет — FString Filename = FPaths::Combine(WorkspaceRoot, PathNode->GetContent());
2071         Вызывает FPaths::NormalizeFilename(Filename)
2072         Если (!OutFiles.Contains(Filename))
2074           Вызывает OutFiles.Add(Filename)
2081 Возвращает true
```

<a id="sym-153918"></a>

## PlasticSourceControlParsers::ParseMergeResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.cpp, строка 2084 · function

```
bool PlasticSourceControlParsers::ParseMergeResults(const FString & InResult,TArray<FString> & OutFiles)
```

AST с фрагментами · строки 2084–2104

```
2086 Объявляет — bool bResult = false;
2088 Объявляет — FXmlFile XmlFile;
2090 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseMergeResults::LoadXml)
2091 Записывает в bResult значение XmlFile.LoadFile(InResult, EConstructMethod::ConstructFromBuffer)
2093 Если (bResult)
2095   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlParsers::ParseMergeResults::ParseXml)
2096   Записывает в bResult значение ParseMergeResults(XmlFile, OutFiles)
2098 Иначе
2100   Вызывает UE_LOGF(LogSourceControl, Error, "ParseMergeResults: XML parse error '%ls'", *XmlFile.GetLastError())
2103 Возвращает bResult
```

<a id="sym-153919"></a>

## PlasticSourceControlParsers::ParseLockInfo

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 18 · prototype

```
FPlasticSourceControlLock PlasticSourceControlParsers::ParseLockInfo(const FString & InResult)
```

[Разбор связанной реализации](symbols-0154.md#sym-153880)

<a id="sym-153920"></a>

## PlasticSourceControlParsers::FPlasticMergeConflictParser::FPlasticMergeConflictParser

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 23 · prototype

```
PlasticSourceControlParsers::FPlasticMergeConflictParser::FPlasticMergeConflictParser(const FString & InResult)
```

[Разбор связанной реализации](symbols-0154.md#sym-153885)

<a id="sym-153921"></a>

## PlasticSourceControlParsers::FRemoveRedundantErrors::FRemoveRedundantErrors

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 35 · function

```
PlasticSourceControlParsers::FRemoveRedundantErrors::FRemoveRedundantErrors(const FString & InFilter)
```

AST · строки 35–38

```
36 Инициализирует — : Filter(InFilter)
37 Пустое тело функции.
```

<a id="sym-153922"></a>

## PlasticSourceControlParsers::FRemoveRedundantErrors::operator ()

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 40 · function

```
bool PlasticSourceControlParsers::FRemoveRedundantErrors::operator ()(const FString & String) const
```

AST · строки 40–48

```
42 Если (String.Contains(Filter))
44   Возвращает true
47 Возвращает false
```

<a id="sym-153923"></a>

## PlasticSourceControlParsers::ParseProfileInfo

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 54 · prototype

```
bool PlasticSourceControlParsers::ParseProfileInfo(TArray<FString> & InResults,const FString & InServerUrl,FString & OutUserName)
```

[Разбор связанной реализации](symbols-0154.md#sym-153870)

<a id="sym-153924"></a>

## PlasticSourceControlParsers::ParseWorkspaceInfo

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 56 · prototype

```
bool PlasticSourceControlParsers::ParseWorkspaceInfo(TArray<FString> & InResults,FString & OutWorkspaceSelector,FString & OutBranchName,FString & OutRepositoryName,FString & OutServerUrl)
```

[Разбор связанной реализации](symbols-0154.md#sym-153871)

<a id="sym-153925"></a>

## PlasticSourceControlParsers::GetChangesetFromWorkspaceStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 58 · prototype

```
bool PlasticSourceControlParsers::GetChangesetFromWorkspaceStatus(const TArray<FString> & InResults,int32 & OutChangeset)
```

[Разбор связанной реализации](symbols-0154.md#sym-153872)

<a id="sym-153926"></a>

## PlasticSourceControlParsers::ParseFileStatusResult

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 60 · prototype

```
void PlasticSourceControlParsers::ParseFileStatusResult(TArray<FString> && InFiles,const TArray<FString> & InResults,TArray<FPlasticSourceControlState> & OutStates)
```

[Разбор связанной реализации](symbols-0154.md#sym-153875)

<a id="sym-153927"></a>

## PlasticSourceControlParsers::ParseDirectoryStatusResult

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 62 · prototype

```
void PlasticSourceControlParsers::ParseDirectoryStatusResult(const FString & InDir,const TArray<FString> & InResults,TArray<FPlasticSourceControlState> & OutStates)
```

[Разбор связанной реализации](symbols-0154.md#sym-153876)

<a id="sym-153928"></a>

## PlasticSourceControlParsers::ParseFileinfoResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 64 · prototype

```
void PlasticSourceControlParsers::ParseFileinfoResults(const TArray<FString> & InResults,TArray<FPlasticSourceControlState> & InOutStates)
```

[Разбор связанной реализации](symbols-0154.md#sym-153884)

<a id="sym-153929"></a>

## PlasticSourceControlParsers::ParseHistoryResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 66 · prototype

```
bool PlasticSourceControlParsers::ParseHistoryResults(const bool bInUpdateHistory,const FString & InXmlFilename,TArray<FPlasticSourceControlState> & InOutStates)
```

[Разбор связанной реализации](symbols-0154.md#sym-153891)

<a id="sym-153930"></a>

## PlasticSourceControlParsers::ParseUpdateResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 68 · prototype

```
bool PlasticSourceControlParsers::ParseUpdateResults(const FString & InResults,TArray<FString> & OutFiles)
```

[Разбор связанной реализации](symbols-0154.md#sym-153893)

<a id="sym-153931"></a>

## PlasticSourceControlParsers::ParseUpdateResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 69 · prototype

```
bool PlasticSourceControlParsers::ParseUpdateResults(const TArray<FString> & InResults,TArray<FString> & OutFiles)
```

[Разбор связанной реализации](symbols-0154.md#sym-153894)

<a id="sym-153932"></a>

## PlasticSourceControlParsers::ParseCheckInResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 71 · prototype

```
FText PlasticSourceControlParsers::ParseCheckInResults(const TArray<FString> & InResults)
```

[Разбор связанной реализации](symbols-0154.md#sym-153895)

<a id="sym-153933"></a>

## PlasticSourceControlParsers::ParseChangelistsResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 73 · prototype

```
bool PlasticSourceControlParsers::ParseChangelistsResults(const FString & InXmlFilename,TArray<FPlasticSourceControlChangelistState> & OutChangelistsStates,TArray<TArray<FPlasticSourceControlState>> & OutCLFilesStates)
```

[Разбор связанной реализации](symbols-0154.md#sym-153899)

<a id="sym-153934"></a>

## PlasticSourceControlParsers::ParseShelveDiffResult

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 75 · prototype

```
bool PlasticSourceControlParsers::ParseShelveDiffResult(const FString InWorkspaceRoot,TArray<FString> && InResults,FPlasticSourceControlChangelistState & InOutChangelistsState)
```

[Разбор связанной реализации](symbols-0154.md#sym-153901)

<a id="sym-153935"></a>

## PlasticSourceControlParsers::ParseShelveDiffResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 76 · prototype

```
bool PlasticSourceControlParsers::ParseShelveDiffResults(const FString InWorkspaceRoot,TArray<FString> && InResults,TArray<FPlasticSourceControlRevision> & OutBaseRevisions)
```

[Разбор связанной реализации](symbols-0154.md#sym-153904)

<a id="sym-153936"></a>

## PlasticSourceControlParsers::ParseShelvesResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 78 · prototype

```
bool PlasticSourceControlParsers::ParseShelvesResults(const FString & InResults,TArray<FPlasticSourceControlChangelistState> & InOutChangelistsStates)
```

[Разбор связанной реализации](symbols-0154.md#sym-153903)

<a id="sym-153937"></a>

## PlasticSourceControlParsers::ParseShelvesResult

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 79 · prototype

```
bool PlasticSourceControlParsers::ParseShelvesResult(const FString & InResults,FString & OutComment,FDateTime & OutDate,FString & OutOwner)
```

[Разбор связанной реализации](symbols-0154.md#sym-153907)

<a id="sym-153938"></a>

## PlasticSourceControlParsers::ParseChangesetsResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 81 · prototype

```
bool PlasticSourceControlParsers::ParseChangesetsResults(const FString & InXmlFilename,TArray<FPlasticSourceControlChangesetRef> & OutChangesets)
```

[Разбор связанной реализации](symbols-0154.md#sym-153909)

<a id="sym-153939"></a>

## PlasticSourceControlParsers::ParseLogResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 82 · prototype

```
bool PlasticSourceControlParsers::ParseLogResults(const FString & InXmlFilename,const FPlasticSourceControlChangesetRef & InChangeset,TArray<FPlasticSourceControlStateRef> & OutFiles)
```

[Разбор связанной реализации](symbols-0154.md#sym-153914)

<a id="sym-153940"></a>

## PlasticSourceControlParsers::ParseBranchesResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 84 · prototype

```
bool PlasticSourceControlParsers::ParseBranchesResults(const FString & InXmlFilename,TArray<FPlasticSourceControlBranchRef> & OutBranches)
```

[Разбор связанной реализации](symbols-0154.md#sym-153916)

<a id="sym-153941"></a>

## PlasticSourceControlParsers::ParseMergeResults

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlParsers.h, строка 86 · prototype

```
bool PlasticSourceControlParsers::ParseMergeResults(const FString & InResult,TArray<FString> & OutFiles)
```

[Разбор связанной реализации](symbols-0154.md#sym-153918)

<a id="sym-153942"></a>

## FPlasticSourceControlProvider::FPlasticSourceControlProvider

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 36 · function

```
FPlasticSourceControlProvider::FPlasticSourceControlProvider()
```

AST · строки 36–41

```
38 Вызывает PlasticSourceControlSettings.LoadSettings()
40 Вызывает UPackage::PackageSavedWithContextEvent.AddRaw(this, &FPlasticSourceControlProvider::HandlePackageSaved)
```

<a id="sym-153943"></a>

## FPlasticSourceControlProvider::~FPlasticSourceControlProvider

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 43 · function

```
FPlasticSourceControlProvider::~FPlasticSourceControlProvider()
```

Передаёт управление UPackage::PackageSavedWithContextEvent.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает UPackage::PackageSavedWithContextEvent.RemoveAll(this)
```

<a id="sym-153944"></a>

## FPlasticSourceControlProvider::Init

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 48 · function

```
void FPlasticSourceControlProvider::Init(bool bForceConnection)
```

AST · строки 48–87

```
51 Если (!bPlasticAvailable)
53   Объявляет — const TSharedPtr<IPlugin> Plugin = FPlasticSourceControlModule::GetPlugin();
54   Если (Plugin.IsValid())
56     Записывает в PluginVersion значение Plugin->GetDescriptor().VersionName
57     Вызывает UE_LOGF(LogSourceControl, Log, "Unity Version Control (formerly Plastic SCM) plugin %ls", *PluginVersion)
60   Вызывает CheckPlasticAvailability()
62   Вызывает FMessageLog("SourceControl").Info(FText::Format(LOCTEXT("PluginVersion", "Unity Version Control (formerly Plastic SCM) {0} (plugin {1})"), FText::FromString(PlasticScmVersion.String), FText::FromString(PluginVersion)))
66   Если (AccessSettings().GetEnableVerboseLogs())
68     Вызывает PlasticSourceControlUtils::SwitchVerboseLogs(true)
72 Если (bForceConnection && bPlasticAvailable && bWorkspaceFound && !bServerAvailable)
74   Объявляет — TArray<FString> InfoMessages, ErrorMessages;
75   Объявляет — TArray<FString> Parameters;
77   Записывает в bServerAvailable значение PlasticSourceControlUtils::RunCheckConnection(WorkspaceSelector, BranchName, RepositoryName, ServerUrl, InfoMessages, ErrorMessages)
78   Если (!bServerAvailable)
80     Объявляет — FMessageLog SourceControlLog("SourceControl");
81     Перебор — for (const FString& ErrorMessage : ErrorMessages)
83       Вызывает SourceControlLog.Error(FText::FromString(ErrorMessage))
```

<a id="sym-153945"></a>

## FPlasticSourceControlProvider::CheckPlasticAvailability

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 89 · function

```
void FPlasticSourceControlProvider::CheckPlasticAvailability()
```

AST · строки 89–150

```
91 Объявляет — FString PathToPlasticBinary = AccessSettings().GetBinaryPath();
92 Если (PathToPlasticBinary.IsEmpty())
94   Записывает в bPlasticAvailable значение false
97   Записывает в PathToPlasticBinary значение PlasticSourceControlUtils::FindPlasticBinaryPath()
98   Если (!PathToPlasticBinary.IsEmpty())
100     Вызывает AccessSettings().SetBinaryPath(PathToPlasticBinary)
104 Если (!PathToPlasticBinary.IsEmpty())
106   Объявляет — const FString PathToProjectDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
109   Записывает в bPlasticAvailable значение PlasticSourceControlShell::Launch(PathToPlasticBinary, PathToProjectDir)
110   Если (!bPlasticAvailable)
112     Завершает вызов без значения
115   Записывает в bPlasticAvailable значение PlasticSourceControlUtils::GetPlasticScmVersion(PlasticScmVersion)
116   Если (!bPlasticAvailable)
118     Завершает вызов без значения
121   Объявляет — FString ActualPathToPlasticBinary;
122   Вызывает PlasticSourceControlUtils::GetCmLocation(ActualPathToPlasticBinary)
125   Записывает в bWorkspaceFound значение PlasticSourceControlUtils::GetWorkspacePath(PathToProjectDir, PathToWorkspaceRoot)
127   Записывает в bUsesLocalReadOnlyState значение PlasticSourceControlUtils::GetConfigSetFilesAsReadOnly()
130   Вызывает PlasticSourceControlConsole.Register()
132   Если (bWorkspaceFound)
134     Объявляет — TArray<FString> ErrorMessages;
135     Вызывает PlasticSourceControlUtils::GetWorkspaceInfo(WorkspaceSelector, BranchName, RepositoryName, ServerUrl, ErrorMessages)
136     Записывает в UserName значение PlasticSourceControlUtils::GetProfileUserName(ServerUrl)
138   Иначе
141     Объявляет — FFormatNamedArguments Args;
142     Вызывает Args.Add(TEXT("WorkspacePath"), FText::FromString(PathToWorkspaceRoot))
143     Вызывает FMessageLog("SourceControl").Info(FText::Format(LOCTEXT("NotInAWorkspace", "{WorkspacePath} is not in a workspace."), Args))
146     Записывает в ServerUrl значение PlasticSourceControlUtils::GetConfigDefaultRepServer()
147     Записывает в UserName значение PlasticSourceControlUtils::GetDefaultUserName()
```

<a id="sym-153946"></a>

## FPlasticSourceControlProvider::Close

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 152 · function

```
void FPlasticSourceControlProvider::Close()
```

AST · строки 152–167

```
155 Вызывает StateCache.Empty()
157 Вызывает PlasticSourceControlShell::Terminate()
159 Вызывает PlasticSourceControlMenu.Unregister()
161 Вызывает PlasticSourceControlConsole.Unregister()
163 Записывает в bServerAvailable значение false
164 Записывает в bPlasticAvailable значение false
165 Записывает в bWorkspaceFound значение false
166 Вызывает UserName.Empty()
```

<a id="sym-153947"></a>

## FPlasticSourceControlProvider::GetStateInternal

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 169 · function

```
TSharedRef<FPlasticSourceControlState,ESPMode::ThreadSafe> FPlasticSourceControlProvider::GetStateInternal(const FString & InFilename)
```

AST · строки 169–184

```
171 Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe>* State = StateCache.Find(InFilename);
172 Если (State != NULL)
175   Возвращает (*State)
177 Иначе
180   Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> NewState = MakeShareable(new FPlasticSourceControlState(FString(InFilename)));
181   Вызывает StateCache.Add(InFilename, NewState)
182   Возвращает NewState
```

<a id="sym-153948"></a>

## FPlasticSourceControlProvider::GetStateInternal

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 186 · function

```
TSharedRef<FPlasticSourceControlChangelistState,ESPMode::ThreadSafe> FPlasticSourceControlProvider::GetStateInternal(const FPlasticSourceControlChangelist & InChangelist)
```

AST · строки 186–201

```
188 Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe>* State = ChangelistsStateCache.Find(InChangelist);
189 Если (State != NULL)
192   Возвращает (*State)
194 Иначе
197   Объявляет — TSharedRef<FPlasticSourceControlChangelistState, ESPMode::ThreadSafe> NewState = MakeShared<FPlasticSourceControlChangelistState>(InChangelist);
198   Вызывает ChangelistsStateCache.Add(InChangelist, NewState)
199   Возвращает NewState
```

<a id="sym-153949"></a>

## FPlasticSourceControlProvider::HandlePackageSaved

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 204 · function

```
void FPlasticSourceControlProvider::HandlePackageSaved(const FString & InPackageFilename,UPackage * InPackage,FObjectPostSaveContext InObjectSaveContext)
```

AST · строки 204–217

```
206 Объявляет — const FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(InPackageFilename);
207 Объявляет — auto FileState = GetStateInternal(AbsoluteFilename);
213 Если (FileState->WorkspaceState == EWorkspaceState::CheckedOutUnchanged)
215   Записывает в FileState->WorkspaceState значение EWorkspaceState::CheckedOutChanged
```

<a id="sym-153950"></a>

## FPlasticSourceControlProvider::GetStatusText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 219 · function

```
FText FPlasticSourceControlProvider::GetStatusText() const
```

AST · строки 219–261

```
221 Объявляет — FFormatNamedArguments Args;
222 Вызывает Args.Add(TEXT("PlasticScmVersion"), FText::FromString(PlasticScmVersion.String))
223 Вызывает Args.Add(TEXT("PluginVersion"), FText::FromString(PluginVersion))
224 Вызывает Args.Add(TEXT("WorkspacePath"), FText::FromString(PathToWorkspaceRoot))
225 Вызывает Args.Add(TEXT("WorkspaceName"), FText::FromString(WorkspaceName))
226 Вызывает Args.Add(TEXT("WorkspaceSelector"), FText::FromString(WorkspaceSelector))
227 Вызывает Args.Add(TEXT("RepositoryName"), FText::FromString(RepositoryName))
228 Вызывает Args.Add(TEXT("ServerUrl"), FText::FromString(ServerUrl))
230 Если (IsPartialWorkspace())
232   Вызывает Args.Add(TEXT("ChangesetNumber"), FText::FromString(FString::Printf(TEXT("N/A  (Gluon partial workspace)"))))
234 Иначе
236   Вызывает Args.Add(TEXT("ChangesetNumber"), FText::FromString(FString::Printf(TEXT("%d  (regular full workspace)"), ChangesetNumber)))
238 Вызывает Args.Add(TEXT("UserName"), FText::FromString(UserName))
239 Объявляет — const FString DisplayName = PlasticSourceControlUtils::UserNameToDisplayName(UserName);
240 Если (DisplayName != UserName)
242   Вызывает Args.Add(TEXT("DisplayName"), FText::FromString(TEXT("(Display: ") + DisplayName + TEXT(")")))
244 Иначе
246   Вызывает Args.Add(TEXT("DisplayName"), FText::GetEmpty())
249 Объявляет — FText FormattedError;
250 Объявляет — TArray<FString> RecentErrors = GetLastErrors();
251 Если (RecentErrors.Num() > 0)
253   Объявляет — FFormatNamedArguments ErrorArgs;
254   Вызывает ErrorArgs.Add(TEXT("ErrorText"), FText::FromString(RecentErrors[0]))
256   Записывает в FormattedError значение FText::Format(LOCTEXT("PlasticErrorStatusText", "Error: {ErrorText} {UserName}\n\n"), ErrorArgs)
258 Вызывает Args.Add(TEXT("ErrorText"), FormattedError)
260 Возвращает FText::Format(LOCTEXT("PlasticStatusText", "{ErrorText}Unity Version Control (formerly Plastic SCM) {PlasticScmVersion}\t(plugin v{PluginVersion})\nWorkspace: {WorkspaceName}  ({WorkspacePath})\n{WorkspaceSelector}@{RepositoryName}@{ServerUrl}\nChangeset: {ChangesetNumber}\nUser: '{UserName}'  {DisplayName}"), Args)
```

<a id="sym-153951"></a>

## FPlasticSourceControlProvider::GetStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 263 · function

```
TMap<ISourceControlProvider::EStatus,FString> FPlasticSourceControlProvider::GetStatus() const
```

AST · строки 263–280

```
265 Объявляет — TMap<EStatus, FString> Result;
266 Вызывает Result.Add(EStatus::Enabled, IsEnabled() ? TEXT("Yes") : TEXT("No") )
267 Вызывает Result.Add(EStatus::Connected, (IsEnabled() && IsAvailable()) ? TEXT("Yes") : TEXT("No") )
268 Вызывает Result.Add(EStatus::User, UserName)
270 Вызывает Result.Add(EStatus::ScmVersion, PlasticScmVersion.String)
271 Вызывает Result.Add(EStatus::PluginVersion, PluginVersion)
272 Вызывает Result.Add(EStatus::WorkspacePath, PathToWorkspaceRoot)
273 Вызывает Result.Add(EStatus::Workspace, WorkspaceName)
274 Вызывает Result.Add(EStatus::Branch, WorkspaceSelector)
275 Если (!IsPartialWorkspace())
277   Вызывает Result.Add(EStatus::Changeset, FString::Printf(TEXT("%d"), ChangesetNumber))
279 Возвращает Result
```

<a id="sym-153952"></a>

## FPlasticSourceControlProvider::IsEnabled

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 283 · function

```
bool FPlasticSourceControlProvider::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 283–286

```
285 Возвращает true
```

<a id="sym-153953"></a>

## FPlasticSourceControlProvider::IsAvailable

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 289 · function

```
bool FPlasticSourceControlProvider::IsAvailable() const
```

AST · строки 289–292

```
291 Возвращает bServerAvailable
```

<a id="sym-153954"></a>

## FPlasticSourceControlProvider::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 294 · function

```
const FName & FPlasticSourceControlProvider::GetName(void) const
```

Границы Ctags · строки 294–297

```
296 Возвращает ProviderName
```

<a id="sym-153955"></a>

## FPlasticSourceControlProvider::GetCloudOrganization

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 299 · function

```
FString FPlasticSourceControlProvider::GetCloudOrganization() const
```

AST · строки 299–308

```
301 Объявляет — const int32 CloudIndex = ServerUrl.Find(TEXT("@cloud"));
302 Если (CloudIndex > INDEX_NONE)
304   Возвращает ServerUrl.Left(CloudIndex)
307 Возвращает FString()
```

<a id="sym-153956"></a>

## FPlasticSourceControlProvider::SetLastErrors

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 310 · function

```
void FPlasticSourceControlProvider::SetLastErrors(const TArray<FString> & InErrors)
```

AST · строки 310–314

```
312 Объявляет — FScopeLock Lock(&LastErrorsCriticalSection);
313 Записывает в LastErrors значение InErrors
```

<a id="sym-153957"></a>

## FPlasticSourceControlProvider::GetLastErrors

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 316 · function

```
TArray<FString> FPlasticSourceControlProvider::GetLastErrors() const
```

AST · строки 316–321

```
318 Объявляет — FScopeLock Lock(&LastErrorsCriticalSection);
319 Объявляет — TArray<FString> Result = LastErrors;
320 Возвращает Result
```

<a id="sym-153958"></a>

## FPlasticSourceControlProvider::GetState

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 323 · function

```
ECommandResult::Type FPlasticSourceControlProvider::GetState(const TArray<FString> & InFiles,TArray<TSharedRef<ISourceControlState,ESPMode::ThreadSafe>> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 323–344

```
325 Если (!IsEnabled())
327   Возвращает ECommandResult::Failed
330 Объявляет — const TArray<FString> AbsoluteFiles = SourceControlHelpers::AbsoluteFilenames(InFiles);
332 Если (InStateCacheUsage == EStateCacheUsage::ForceUpdate)
334   Вызывает UE_LOGF(LogSourceControl, Log, "GetState: ForceUpdate")
335   Вызывает Execute(ISourceControlOperation::Create<FUpdateStatus>(), AbsoluteFiles)
338 Перебор — for (const FString& AbsoluteFile : AbsoluteFiles)
340   Вызывает OutState.Add(GetStateInternal(AbsoluteFile))
343 Возвращает ECommandResult::Succeeded
```

<a id="sym-153959"></a>

## FPlasticSourceControlProvider::GetState

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 346 · function

```
ECommandResult::Type FPlasticSourceControlProvider::GetState(const TArray<FSourceControlChangelistRef> & InChangelists,TArray<FSourceControlChangelistStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 346–368

```
348 Если (!IsEnabled())
350   Возвращает ECommandResult::Failed
353 Если (InStateCacheUsage == EStateCacheUsage::ForceUpdate)
355   Объявляет — TSharedRef<class FUpdatePendingChangelistsStatus, ESPMode::ThreadSafe> UpdatePendingChangelistsOperation = ISourceControlOperation::Create<FUpdatePendingChangelistsStatus>();
356   Вызывает UpdatePendingChangelistsOperation->SetChangelistsToUpdate(InChangelists)
358   Вызывает ISourceControlProvider::Execute(UpdatePendingChangelistsOperation, EConcurrency::Synchronous)
361 Перебор — for (FSourceControlChangelistRef Changelist : InChangelists)
363   Объявляет — FPlasticSourceControlChangelistRef PlasticChangelist = StaticCastSharedRef<FPlasticSourceControlChangelist>(Changelist);
364   Вызывает OutState.Add(GetStateInternal(PlasticChangelist.Get()))
367 Возвращает ECommandResult::Succeeded
```

<a id="sym-153960"></a>

## FPlasticSourceControlProvider::RemoveChangelistFromCache

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 370 · function

```
bool FPlasticSourceControlProvider::RemoveChangelistFromCache(const FPlasticSourceControlChangelist & Changelist)
```

AST · строки 370–373

```
372 Возвращает ChangelistsStateCache.Remove(Changelist) > 0
```

<a id="sym-153961"></a>

## FPlasticSourceControlProvider::GetCachedStateByPredicate

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 375 · function

```
TArray<FSourceControlChangelistStateRef> FPlasticSourceControlProvider::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlChangelistStateRef &)> Predicate) const
```

AST · строки 375–387

```
377 Объявляет — TArray<FSourceControlChangelistStateRef> Result;
378 Перебор — for (const auto& CacheItem : ChangelistsStateCache)
380   Объявляет — FSourceControlChangelistStateRef State = CacheItem.Value;
381   Если (Predicate(State))
383     Вызывает Result.Add(State)
386 Возвращает Result
```

<a id="sym-153962"></a>

## FPlasticSourceControlProvider::GetCachedStateByPredicate

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 389 · function

```
TArray<FSourceControlStateRef> FPlasticSourceControlProvider::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlStateRef &)> Predicate) const
```

AST · строки 389–401

```
391 Объявляет — TArray<FSourceControlStateRef> Result;
392 Перебор — for (const auto& CacheItem : StateCache)
394   Объявляет — FSourceControlStateRef State = CacheItem.Value;
395   Если (Predicate(State))
397     Вызывает Result.Add(State)
400 Возвращает Result
```

<a id="sym-153963"></a>

## FPlasticSourceControlProvider::RemoveFileFromCache

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 403 · function

```
bool FPlasticSourceControlProvider::RemoveFileFromCache(const FString & Filename)
```

AST · строки 403–406

```
405 Возвращает StateCache.Remove(Filename) > 0
```

<a id="sym-153964"></a>

## FPlasticSourceControlProvider::RegisterSourceControlStateChanged_Handle

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 408 · function

```
FDelegateHandle FPlasticSourceControlProvider::RegisterSourceControlStateChanged_Handle(const FSourceControlStateChanged::FDelegate & SourceControlStateChanged)
```

Возвращает результат OnSourceControlStateChanged.Add с аргументами SourceControlStateChanged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает OnSourceControlStateChanged.Add(SourceControlStateChanged)
```

<a id="sym-153965"></a>

## FPlasticSourceControlProvider::UnregisterSourceControlStateChanged_Handle

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 413 · function

```
void FPlasticSourceControlProvider::UnregisterSourceControlStateChanged_Handle(FDelegateHandle Handle)
```

Передаёт управление OnSourceControlStateChanged.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 413–416

```
415 Вызывает OnSourceControlStateChanged.Remove(Handle)
```

<a id="sym-153966"></a>

## FPlasticSourceControlProvider::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 418 · function

```
ECommandResult::Type FPlasticSourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 418–466

```
420 Если (!bWorkspaceFound && !(InOperation->GetName() == "Connect") && !(InOperation->GetName() == "MakeWorkspace"))
422   Вызывает UE_LOGF(LogSourceControl, Warning, "'%ls': only Connect operation allowed without a workspace", *InOperation->GetName().ToString())
423   Вызывает InOperationCompleteDelegate.ExecuteIfBound(InOperation, ECommandResult::Failed)
424   Возвращает ECommandResult::Failed
428 Объявляет — TSharedPtr<IPlasticSourceControlWorker, ESPMode::ThreadSafe> Worker = CreateWorker(InOperation->GetName());
429 Если (!Worker.IsValid())
432   Объявляет — FFormatNamedArguments Arguments;
433   Вызывает Arguments.Add(TEXT("OperationName"), FText::FromName(InOperation->GetName()))
434   Вызывает Arguments.Add(TEXT("ProviderName"), FText::FromName(GetName()))
435   Объявляет — FText Message = FText::Format(LOCTEXT("UnsupportedOperation", "Operation '{OperationName}' not supported by revision control provider '{ProviderName}'"), Arguments);
437   Вызывает FMessageLog("SourceControl").Error(Message)
438   Вызывает InOperation->AddErrorMessge(Message)
440   Вызывает InOperationCompleteDelegate.ExecuteIfBound(InOperation, ECommandResult::Failed)
441   Возвращает ECommandResult::Failed
444 Объявляет — FPlasticSourceControlCommand* Command = new FPlasticSourceControlCommand(InOperation, Worker.ToSharedRef());
445 Записывает в Command->Files значение SourceControlHelpers::AbsoluteFilenames(InFiles)
446 Записывает в Command->OperationCompleteDelegate значение InOperationCompleteDelegate
448 Объявляет — TSharedPtr<FPlasticSourceControlChangelist, ESPMode::ThreadSafe> ChangelistPtr = StaticCastSharedPtr<FPlasticSourceControlChangelist>(InChangelist);
449 Записывает в Command->Changelist значение ChangelistPtr ? ChangelistPtr.ToSharedRef().Get() : FPlasticSourceControlChangelist()
452 Если (InConcurrency == EConcurrency::Synchronous)
454   Записывает в Command->bAutoDelete значение false
456   Вызывает UE_LOGF(LogSourceControl, Log, "ExecuteSynchronousCommand: %ls", *InOperation->GetName().ToString())
457   Возвращает ExecuteSynchronousCommand(*Command, InOperation->GetInProgressString())
459 Иначе
461   Записывает в Command->bAutoDelete значение true
463   Вызывает UE_LOGF(LogSourceControl, Log, "IssueAsynchronousCommand: %ls", *InOperation->GetName().ToString())
464   Возвращает IssueCommand(*Command)
```

<a id="sym-153967"></a>

## FPlasticSourceControlProvider::CanExecuteOperation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 468 · function

```
bool FPlasticSourceControlProvider::CanExecuteOperation(const FSourceControlOperationRef & InOperation) const
```

AST · строки 468–471

```
470 Возвращает WorkersMap.Find(InOperation->GetName()) != nullptr
```

<a id="sym-153968"></a>

## FPlasticSourceControlProvider::CanCancelOperation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 473 · function

```
bool FPlasticSourceControlProvider::CanCancelOperation(const FSourceControlOperationRef & InOperation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 473–476

```
475 Возвращает false
```

<a id="sym-153969"></a>

## FPlasticSourceControlProvider::CancelOperation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 478 · function

```
void FPlasticSourceControlProvider::CancelOperation(const FSourceControlOperationRef & InOperation)
```

AST · строки 478–480

```
479 Пустое тело функции.
```

<a id="sym-153970"></a>

## FPlasticSourceControlProvider::UsesLocalReadOnlyState

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 482 · function

```
bool FPlasticSourceControlProvider::UsesLocalReadOnlyState() const
```

AST · строки 482–485

```
484 Возвращает bUsesLocalReadOnlyState
```

<a id="sym-153971"></a>

## FPlasticSourceControlProvider::UsesChangelists

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 487 · function

```
bool FPlasticSourceControlProvider::UsesChangelists() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 487–491

```
490 Возвращает true
```

<a id="sym-153972"></a>

## FPlasticSourceControlProvider::UsesUncontrolledChangelists

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 493 · function

```
bool FPlasticSourceControlProvider::UsesUncontrolledChangelists() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 493–496

```
495 Возвращает true
```

<a id="sym-153973"></a>

## FPlasticSourceControlProvider::UsesCheckout

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 498 · function

```
bool FPlasticSourceControlProvider::UsesCheckout() const
```

AST · строки 498–501

```
500 Возвращает GetDefault<UPlasticSourceControlProjectSettings>()->bPromptForCheckoutOnChange
```

<a id="sym-153974"></a>

## FPlasticSourceControlProvider::UsesFileRevisions

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 503 · function

```
bool FPlasticSourceControlProvider::UsesFileRevisions() const
```

Возвращает результат IsPartialWorkspace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–506

```
505 Возвращает IsPartialWorkspace()
```

<a id="sym-153975"></a>

## FPlasticSourceControlProvider::UsesSnapshots

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 508 · function

```
bool FPlasticSourceControlProvider::UsesSnapshots() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 508–511

```
510 Возвращает false
```

<a id="sym-153976"></a>

## FPlasticSourceControlProvider::UsesSoftRevertOnDelete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 513 · function

```
bool FPlasticSourceControlProvider::UsesSoftRevertOnDelete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 513–516

```
515 Возвращает false
```

<a id="sym-153977"></a>

## FPlasticSourceControlProvider::AllowsDiffAgainstDepot

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 518 · function

```
bool FPlasticSourceControlProvider::AllowsDiffAgainstDepot() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 518–521

```
520 Возвращает true
```

<a id="sym-153978"></a>

## FPlasticSourceControlProvider::HasChangesToSync

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 523 · function

```
TOptional<bool> FPlasticSourceControlProvider::HasChangesToSync() const
```

AST · строки 523–526

```
525 Возвращает TOptional<bool>()
```

<a id="sym-153979"></a>

## FPlasticSourceControlProvider::HasChangesToCheckIn

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 528 · function

```
TOptional<bool> FPlasticSourceControlProvider::HasChangesToCheckIn() const
```

AST · строки 528–531

```
530 Возвращает TOptional<bool>()
```

<a id="sym-153980"></a>

## FPlasticSourceControlProvider::CreateWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 533 · function

```
TSharedPtr<IPlasticSourceControlWorker,ESPMode::ThreadSafe> FPlasticSourceControlProvider::CreateWorker(const FName & InOperationName)
```

AST · строки 533–542

```
535 Объявляет — const FGetPlasticSourceControlWorker* Operation = WorkersMap.Find(InOperationName);
536 Если (Operation != nullptr)
538   Возвращает Operation->Execute(*this)
541 Возвращает nullptr
```

<a id="sym-153981"></a>

## FPlasticSourceControlProvider::RegisterWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 544 · function

```
void FPlasticSourceControlProvider::RegisterWorker(const FName & InName,const FGetPlasticSourceControlWorker & InDelegate)
```

Передаёт управление WorkersMap.Add с аргументами InName, InDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 544–547

```
546 Вызывает WorkersMap.Add(InName, InDelegate)
```

<a id="sym-153982"></a>

## FPlasticSourceControlProvider::OutputCommandMessages

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 549 · function

```
void FPlasticSourceControlProvider::OutputCommandMessages(const FPlasticSourceControlCommand & InCommand) const
```

AST · строки 549–569

```
554 Вызывает check(IsInGameThread())
556 Объявляет — FMessageLog SourceControlLog("SourceControl");
558 Перебор — for (const FString& ErrorMessage : InCommand.ErrorMessages)
560   Вызывает SourceControlLog.Error(FText::Format(LOCTEXT("OutputCommandMessagesFormatError", "Command: {0}, Error: {1}"), FText::FromName(InCommand.Operation->GetName()), FText::FromString(ErrorMessage)))
564 Перебор — for (const FString& InfoMessage : InCommand.InfoMessages)
566   Вызывает SourceControlLog.Info(FText::Format(LOCTEXT("OutputCommandMessagesFormatInfo", "Command: {0}, Info: {1}"), FText::FromName(InCommand.Operation->GetName()), FText::FromString(InfoMessage)))
```

<a id="sym-153983"></a>

## FPlasticSourceControlProvider::UpdateWorkspaceStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 571 · function

```
void FPlasticSourceControlProvider::UpdateWorkspaceStatus(const class FPlasticSourceControlCommand & InCommand)
```

AST · строки 571–648

```
573 Если (InCommand.Operation->GetName() == "Connect")
576   Записывает в bServerAvailable значение InCommand.bCommandSuccessful
577   Записывает в bWorkspaceFound значение !InCommand.WorkspaceName.IsEmpty()
579   Записывает в WorkspaceName значение InCommand.WorkspaceName
580   Записывает в RepositoryName значение InCommand.RepositoryName
581   Записывает в ServerUrl значение InCommand.ServerUrl
584   Если (!IsRunningCommandlet())
586     Если (bPlasticAvailable)
588       Если (PlasticScmVersion < PlasticSourceControlVersions::OldestSupported)
590         Объявляет — FFormatNamedArguments Args;
591         Вызывает Args.Add(TEXT("PlasticScmVersion"), FText::FromString(PlasticScmVersion.String))
592         Вызывает Args.Add(TEXT("OldestSupportedPlasticScmVersion"), FText::FromString(PlasticSourceControlVersions::OldestSupported.String))
593         Объявляет — const FText UnsupportedVersionWarning = FText::Format(LOCTEXT("Plastic_UnsupportedVersion", "Unity Version Control {PlasticScmVersion} is not supported anymore by this plugin.\nUnity Version Control {OldestSupportedPlasticScmVersion} or a more recent version is required.\nPlease upgrade to the latest version."), Args);
594         Вызывает FMessageLog("SourceControl").Warning(UnsupportedVersionWarning)
595         Вызывает FMessageDialog::Open( EAppMsgCategory::Warning, EAppMsgType::Ok, UnsupportedVersionWarning , LOCTEXT("Plastic_UnsuportedVersionTitle", "Unsupported version!") )
602     Иначе
602       Если (InCommand.ErrorMessages.Num() > 0)
604         Вызывает FMessageDialog::Open( EAppMsgCategory::Error, EAppMsgType::Ok, FText::FromString(InCommand.ErrorMessages[0]))
610   Если (bWorkspaceFound)
613     Вызывает PlasticSourceControlMenu.Unregister()
614     Вызывает PlasticSourceControlMenu.Register()
617   Вызывает SetLastErrors(InCommand.ErrorMessages)
619 Иначе
619   Если (InCommand.bConnectionDropped)
622     Записывает в bServerAvailable значение false
624     Вызывает SetLastErrors(InCommand.ErrorMessages)
626   Иначе
626     Если (!bServerAvailable)
628       Записывает в bServerAvailable значение InCommand.bCommandSuccessful
629       Если (bServerAvailable)
631         Вызывает SetLastErrors(TArray<FString>())
636 Если (InCommand.ChangesetNumber != 0)
638   Записывает в ChangesetNumber значение InCommand.ChangesetNumber
640 Если (!InCommand.BranchName.IsEmpty())
642   Записывает в BranchName значение InCommand.BranchName
644 Если (!InCommand.WorkspaceSelector.IsEmpty())
646   Записывает в WorkspaceSelector значение InCommand.WorkspaceSelector
```

<a id="sym-153984"></a>

## FPlasticSourceControlProvider::Tick

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 650 · function

```
void FPlasticSourceControlProvider::Tick()
```

AST · строки 650–706

```
652 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticSourceControlProvider::Tick)
654 Объявляет — bool bStatesUpdated = false;
655 Цикл — for (int32 CommandIndex = 0; CommandIndex < CommandQueue.Num(); ++CommandIndex)
657   Объявляет — FPlasticSourceControlCommand& Command = *CommandQueue[CommandIndex];
658   Если (Command.bExecuteProcessed)
661     Вызывает CommandQueue.RemoveAt(CommandIndex)
664     Вызывает UpdateWorkspaceStatus(Command)
667     Обновляет bStatesUpdated операцией |= с Command.Worker->UpdateStates()
670     Вызывает OutputCommandMessages(Command)
672     Если (Command.Files.Num() > 1)
674       Вызывает UE_LOGF(LogSourceControl, Log, "%ls of %d items processed in %.3lfs", *Command.Operation->GetName().ToString(), Command.Files.Num(), (FPlatformTime::Seconds() - Command.StartTimestamp))
676     Иначе
676       Если (Command.Files.Num() == 1)
678         Вызывает UE_LOGF(LogSourceControl, Log, "%ls of %ls processed in %.3lfs", *Command.Operation->GetName().ToString(), *Command.Files[0], (FPlatformTime::Seconds() - Command.StartTimestamp))
680       Иначе
682         Вызывает UE_LOGF(LogSourceControl, Log, "%ls processed in %.3lfs", *Command.Operation->GetName().ToString(), (FPlatformTime::Seconds() - Command.StartTimestamp))
686     Вызывает Command.ReturnResults()
689     Если (Command.bAutoDelete)
692       Операция — delete &Command
697     Выходит из ближайшего цикла или switch — break;
701 Если (bStatesUpdated)
703   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticSourceControlProvider::Tick::BroadcastStateUpdate)
704   Вызывает OnSourceControlStateChanged.Broadcast()
```

<a id="sym-153985"></a>

## FPlasticSourceControlProvider::GetLabels

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 708 · function

```
TArray<TSharedRef<ISourceControlLabel>> FPlasticSourceControlProvider::GetLabels(const FString & InMatchingSpec) const
```

AST · строки 708–716

```
710 Объявляет — TArray< TSharedRef<ISourceControlLabel> > Tags;
715 Возвращает Tags
```

<a id="sym-153986"></a>

## FPlasticSourceControlProvider::GetChangelists

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 718 · function

```
TArray<FSourceControlChangelistRef> FPlasticSourceControlProvider::GetChangelists(EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 718–736

```
720 Если (!IsEnabled())
722   Возвращает TArray<FSourceControlChangelistRef>()
725 Если (InStateCacheUsage == EStateCacheUsage::ForceUpdate)
727   Объявляет — TSharedRef<class FUpdatePendingChangelistsStatus, ESPMode::ThreadSafe> UpdatePendingChangelistsOperation = ISourceControlOperation::Create<FUpdatePendingChangelistsStatus>();
728   Вызывает UpdatePendingChangelistsOperation->SetUpdateAllChangelists(true)
730   Вызывает ISourceControlProvider::Execute(UpdatePendingChangelistsOperation, EConcurrency::Synchronous)
733 Объявляет — TArray<FSourceControlChangelistRef> Changelists;
734 Вызывает Algo::Transform(ChangelistsStateCache, Changelists, [](const auto& Pair) { return MakeShared<FPlasticSourceControlChangelist, ESPMode::ThreadSafe>(Pair.Key); })
735 Возвращает Changelists
```

<a id="sym-153987"></a>

## FPlasticSourceControlProvider::GetChangelists::__anonc8cddfd50102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 734 · function

```
FPlasticSourceControlProvider::GetChangelists::__anonc8cddfd50102(const auto& Pair)
```

Лямбда AST · строки 734–734

```
734 Захват лямбды — []
734 Возвращает MakeShared<FPlasticSourceControlChangelist, ESPMode::ThreadSafe>(Pair.Key)
```

<a id="sym-153988"></a>

## FPlasticSourceControlProvider::MakeSettingsWidget

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 739 · function

```
TSharedRef<class SWidget> FPlasticSourceControlProvider::MakeSettingsWidget() const
```

Возвращает результат SNew с аргументами SPlasticSourceControlSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает SNew(SPlasticSourceControlSettings)
```

<a id="sym-153989"></a>

## FPlasticSourceControlProvider::ExecuteSynchronousCommand

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 745 · function

```
ECommandResult::Type FPlasticSourceControlProvider::ExecuteSynchronousCommand(FPlasticSourceControlCommand & InCommand,const FText & Task)
```

AST · строки 745–794

```
747 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPlasticSourceControlProvider::ExecuteSynchronousCommand)
749 Объявляет — ECommandResult::Type Result = ECommandResult::Failed;
753 Объявляет — FScopedSourceControlProgress Progress(Task);
756 Вызывает IssueCommand(InCommand)
759 Цикл с условием — while (!InCommand.bExecuteProcessed)
762   Вызывает Tick()
764   Вызывает Progress.Tick()
767   Вызывает FPlatformProcess::Sleep(0.01f)
771 Вызывает Tick()
773 Если (InCommand.bCommandSuccessful)
775   Записывает в Result значение ECommandResult::Succeeded
777 Иначе
779   Вызывает UE_LOGF(LogSourceControl, Error, "Command '%ls' Failed!", *InCommand.Operation->GetName().ToString())
784 Вызывает check(!InCommand.bAutoDelete)
787 Если (CommandQueue.Contains(&InCommand))
789   Вызывает CommandQueue.Remove(&InCommand)
791 Операция — delete &InCommand
793 Возвращает Result
```

<a id="sym-153990"></a>

## FPlasticSourceControlProvider::IssueCommand

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.cpp, строка 796 · function

```
ECommandResult::Type FPlasticSourceControlProvider::IssueCommand(FPlasticSourceControlCommand & InCommand)
```

AST · строки 796–817

```
798 Если (GThreadPool != nullptr)
801   Вызывает GThreadPool->AddQueuedWork(&InCommand)
802   Вызывает CommandQueue.Add(&InCommand)
803   Возвращает ECommandResult::Succeeded
805 Иначе
809   Объявляет — FText Message(LOCTEXT("NoSCCThreads", "There are no threads available to process the revision control command."));
811   Вызывает FMessageLog("SourceControl").Error(Message)
812   Записывает в InCommand.bCommandSuccessful значение false
813   Вызывает InCommand.Operation->AddErrorMessge(Message)
815   Возвращает InCommand.ReturnResults()
```

<a id="sym-153991"></a>

## FPlasticSourceControlProvider::FPlasticSourceControlProvider

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 22 · prototype

```
FPlasticSourceControlProvider::FPlasticSourceControlProvider()
```

[Разбор связанной реализации](symbols-0154.md#sym-153942)

Комментарий исходника

```
Constructor & destructor
```

<a id="sym-153992"></a>

## FPlasticSourceControlProvider::~FPlasticSourceControlProvider

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 23 · prototype

```
FPlasticSourceControlProvider::~FPlasticSourceControlProvider()
```

[Разбор связанной реализации](symbols-0154.md#sym-153943)

<a id="sym-153993"></a>

## FPlasticSourceControlProvider::Init

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 26 · prototype

```
void FPlasticSourceControlProvider::Init(bool bForceConnection=true)
```

[Разбор связанной реализации](symbols-0154.md#sym-153944)

Комментарий исходника

```
ISourceControlProvider implementation
```

<a id="sym-153994"></a>

## FPlasticSourceControlProvider::Close

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 27 · prototype

```
void FPlasticSourceControlProvider::Close()
```

[Разбор связанной реализации](symbols-0154.md#sym-153946)

<a id="sym-153995"></a>

## FPlasticSourceControlProvider::GetStatusText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 28 · prototype

```
FText FPlasticSourceControlProvider::GetStatusText() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153950)

<a id="sym-153996"></a>

## FPlasticSourceControlProvider::GetStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 29 · prototype

```
TMap<EStatus,FString> FPlasticSourceControlProvider::GetStatus() const
```

Реализация для этой записи пока не установлена.

<a id="sym-153997"></a>

## FPlasticSourceControlProvider::IsEnabled

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 30 · prototype

```
bool FPlasticSourceControlProvider::IsEnabled() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153952)

<a id="sym-153998"></a>

## FPlasticSourceControlProvider::IsAvailable

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 31 · prototype

```
bool FPlasticSourceControlProvider::IsAvailable() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153953)

<a id="sym-153999"></a>

## FPlasticSourceControlProvider::GetName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 32 · prototype

```
const FName & FPlasticSourceControlProvider::GetName(void) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153954)

<a id="sym-154000"></a>

## FPlasticSourceControlProvider::QueryStateBranchConfig

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 33 · function

```
bool FPlasticSourceControlProvider::QueryStateBranchConfig(const FString & ConfigSrc,const FString & ConfigDest)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

