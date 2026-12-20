# Записи 151001–152000

[По модулям](README.md) · [Предыдущий том](symbols-0151.md) · [Следующий том](symbols-0153.md)

<a id="sym-151001"></a>

## FGitSourceControlRevision::GetCheckInIdentifier

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.h, строка 30 · prototype

```
int32 FGitSourceControlRevision::GetCheckInIdentifier() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150986)

<a id="sym-151002"></a>

## FGitSourceControlRevision::GetFileSize

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlRevision.h, строка 31 · prototype

```
int32 FGitSourceControlRevision::GetFileSize() const
```

[Разбор связанной реализации](symbols-0151.md#sym-150987)

<a id="sym-151003"></a>

## FGitSourceControlSettings::GetBinaryPath

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlSettings.cpp, строка 15 · function

```
const FString FGitSourceControlSettings::GetBinaryPath() const
```

AST · строки 15–19

```
17 Объявляет — FScopeLock ScopeLock(&CriticalSection);
18 Возвращает BinaryPath
```

<a id="sym-151004"></a>

## FGitSourceControlSettings::SetBinaryPath

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlSettings.cpp, строка 21 · function

```
bool FGitSourceControlSettings::SetBinaryPath(const FString & InString)
```

AST · строки 21–30

```
23 Объявляет — FScopeLock ScopeLock(&CriticalSection);
24 Объявляет — const bool bChanged = (BinaryPath != InString);
25 Если (bChanged)
27   Записывает в BinaryPath значение InString
29 Возвращает bChanged
```

<a id="sym-151005"></a>

## FGitSourceControlSettings::LoadSettings

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlSettings.cpp, строка 33 · function

```
void FGitSourceControlSettings::LoadSettings()
```

AST · строки 33–38

```
35 Объявляет — FScopeLock ScopeLock(&CriticalSection);
36 Объявляет — const FString& IniFile = SourceControlHelpers::GetSettingsIni();
37 Вызывает GConfig->GetString(*GitSettingsConstants::SettingsSection, TEXT("BinaryPath"), BinaryPath, IniFile)
```

<a id="sym-151006"></a>

## FGitSourceControlSettings::SaveSettings

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlSettings.cpp, строка 40 · function

```
void FGitSourceControlSettings::SaveSettings() const
```

AST · строки 40–45

```
42 Объявляет — FScopeLock ScopeLock(&CriticalSection);
43 Объявляет — const FString& IniFile = SourceControlHelpers::GetSettingsIni();
44 Вызывает GConfig->SetString(*GitSettingsConstants::SettingsSection, TEXT("BinaryPath"), *BinaryPath, IniFile)
```

<a id="sym-151007"></a>

## FGitSourceControlSettings::GetBinaryPath

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlSettings.h, строка 14 · prototype

```
const FString FGitSourceControlSettings::GetBinaryPath() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151003)

Комментарий исходника

```
Get the Git Binary Path
```

<a id="sym-151008"></a>

## FGitSourceControlSettings::SetBinaryPath

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlSettings.h, строка 17 · prototype

```
bool FGitSourceControlSettings::SetBinaryPath(const FString & InString)
```

[Разбор связанной реализации](symbols-0152.md#sym-151004)

Комментарий исходника

```
Set the Git Binary Path
```

<a id="sym-151009"></a>

## FGitSourceControlSettings::LoadSettings

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlSettings.h, строка 20 · prototype

```
void FGitSourceControlSettings::LoadSettings()
```

[Разбор связанной реализации](symbols-0152.md#sym-151005)

Комментарий исходника

```
Load settings from ini file
```

<a id="sym-151010"></a>

## FGitSourceControlSettings::SaveSettings

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlSettings.h, строка 23 · prototype

```
void FGitSourceControlSettings::SaveSettings() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151006)

Комментарий исходника

```
Save settings to ini file
```

<a id="sym-151011"></a>

## FGitSourceControlState::FGitSourceControlState

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 10 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FGitSourceControlState::FGitSourceControlState(const FGitSourceControlState & Other)
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-151012"></a>

## FGitSourceControlState::FGitSourceControlState

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 11 · prototype

```
FGitSourceControlState::FGitSourceControlState(FGitSourceControlState && Other)
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-151013"></a>

## FGitSourceControlState::operator =

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 12 · prototype

```
FGitSourceControlState & FGitSourceControlState::operator =(const FGitSourceControlState & Other)
```

Явное объявление · строки 12–12

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-151014"></a>

## FGitSourceControlState::operator =

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 13 · prototype

```
FGitSourceControlState & FGitSourceControlState::operator =(FGitSourceControlState && Other)
```

Явное объявление · строки 13–13

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-151015"></a>

## FGitSourceControlState::GetHistorySize

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 16 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS int32 FGitSourceControlState::GetHistorySize() const
```

Возвращает результат History.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает History.Num()
```

<a id="sym-151016"></a>

## FGitSourceControlState::GetHistoryItem

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 21 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FGitSourceControlState::GetHistoryItem(int32 HistoryIndex) const
```

AST · строки 21–25

```
23 Вызывает check(History.IsValidIndex(HistoryIndex))
24 Возвращает History[HistoryIndex]
```

<a id="sym-151017"></a>

## FGitSourceControlState::FindHistoryRevision

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 27 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FGitSourceControlState::FindHistoryRevision(int32 RevisionNumber) const
```

AST · строки 27–38

```
29 Перебор — for(const auto& Revision : History)
31   Если (Revision->GetRevisionNumber() == RevisionNumber)
33     Возвращает Revision
37 Возвращает nullptr
```

<a id="sym-151018"></a>

## FGitSourceControlState::FindHistoryRevision

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 40 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FGitSourceControlState::FindHistoryRevision(const FString & InRevision) const
```

AST · строки 40–60

```
43 Если (!ensure(InRevision.Len() >= 7))
45   Возвращает nullptr
48 Перебор — for(const auto& Revision : History)
51   Объявляет — const int32 Len = FMath::Min(Revision->CommitId.Len(), InRevision.Len());
53   Если (Revision->CommitId.Left(Len) == InRevision.Left(Len))
55     Возвращает Revision
59 Возвращает nullptr
```

<a id="sym-151019"></a>

## FGitSourceControlState::GetCurrentRevision

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 62 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FGitSourceControlState::GetCurrentRevision() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 62–65

```
64 Возвращает nullptr
```

<a id="sym-151020"></a>

## FGitSourceControlState::GetResolveInfo

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 67 · function

```
ISourceControlState::FResolveInfo FGitSourceControlState::GetResolveInfo() const
```

AST · строки 67–70

```
69 Возвращает PendingResolveInfo
```

<a id="sym-151021"></a>

## FGitSourceControlState::GetIcon

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 74 · function

```
FSlateIcon FGitSourceControlState::GetIcon() const
```

AST · строки 74–98

```
76 Выбор ветви — switch (WorkingCopyState)
78   Ветка EWorkingCopyState::Modified
79     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.CheckedOut")
80   Ветка EWorkingCopyState::Added
81     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.OpenForAdd")
82   Ветка EWorkingCopyState::Renamed
83   Ветка EWorkingCopyState::Copied
84     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Branched")
85   Ветка EWorkingCopyState::Deleted
86   Ветка EWorkingCopyState::Missing
87     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.MarkedForDelete")
88   Ветка EWorkingCopyState::Conflicted
89     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Conflicted")
90   Ветка EWorkingCopyState::NotControlled
91     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.NotInDepot")
92   Ветка EWorkingCopyState::Unknown
93   Ветка EWorkingCopyState::Unchanged
94   Ветка EWorkingCopyState::Ignored
95   Ветка default
96     Возвращает FSlateIcon()
```

<a id="sym-151022"></a>

## FGitSourceControlState::GetDisplayName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 103 · function

```
FText FGitSourceControlState::GetDisplayName() const
```

AST · строки 103–132

```
105 Выбор ветви — switch(WorkingCopyState)
107   Ветка EWorkingCopyState::Unknown
108     Возвращает LOCTEXT("Unknown", "Unknown")
109   Ветка EWorkingCopyState::Unchanged
110     Возвращает LOCTEXT("Unchanged", "Unchanged")
111   Ветка EWorkingCopyState::Added
112     Возвращает LOCTEXT("Added", "Added")
113   Ветка EWorkingCopyState::Deleted
114     Возвращает LOCTEXT("Deleted", "Deleted")
115   Ветка EWorkingCopyState::Modified
116     Возвращает LOCTEXT("Modified", "Modified")
117   Ветка EWorkingCopyState::Renamed
118     Возвращает LOCTEXT("Renamed", "Renamed")
119   Ветка EWorkingCopyState::Copied
120     Возвращает LOCTEXT("Copied", "Copied")
121   Ветка EWorkingCopyState::Conflicted
122     Возвращает LOCTEXT("ContentsConflict", "Contents Conflict")
123   Ветка EWorkingCopyState::Ignored
124     Возвращает LOCTEXT("Ignored", "Ignored")
125   Ветка EWorkingCopyState::NotControlled
126     Возвращает LOCTEXT("NotControlled", "Not Under Revision Control")
127   Ветка EWorkingCopyState::Missing
128     Возвращает LOCTEXT("Missing", "Missing")
131 Возвращает FText()
```

<a id="sym-151023"></a>

## FGitSourceControlState::GetDisplayTooltip

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 134 · function

```
FText FGitSourceControlState::GetDisplayTooltip() const
```

AST · строки 134–163

```
136 Выбор ветви — switch(WorkingCopyState)
138   Ветка EWorkingCopyState::Unknown
139     Возвращает LOCTEXT("Unknown_Tooltip", "Unknown revision control state")
140   Ветка EWorkingCopyState::Unchanged
141     Возвращает LOCTEXT("Pristine_Tooltip", "There are no modifications")
142   Ветка EWorkingCopyState::Added
143     Возвращает LOCTEXT("Added_Tooltip", "Item is scheduled for addition")
144   Ветка EWorkingCopyState::Deleted
145     Возвращает LOCTEXT("Deleted_Tooltip", "Item is scheduled for deletion")
146   Ветка EWorkingCopyState::Modified
147     Возвращает LOCTEXT("Modified_Tooltip", "Item has been modified")
148   Ветка EWorkingCopyState::Renamed
149     Возвращает LOCTEXT("Renamed_Tooltip", "Item has been renamed")
150   Ветка EWorkingCopyState::Copied
151     Возвращает LOCTEXT("Copied_Tooltip", "Item has been copied")
152   Ветка EWorkingCopyState::Conflicted
153     Возвращает LOCTEXT("ContentsConflict_Tooltip", "The contents of the item conflict with updates received from the repository.")
154   Ветка EWorkingCopyState::Ignored
155     Возвращает LOCTEXT("Ignored_Tooltip", "Item is being ignored.")
156   Ветка EWorkingCopyState::NotControlled
157     Возвращает LOCTEXT("NotControlled_Tooltip", "Item is not under version control.")
158   Ветка EWorkingCopyState::Missing
159     Возвращает LOCTEXT("Missing_Tooltip", "Item is missing (e.g., you moved or deleted it without using Git). This also indicates that a directory is incomplete (a checkout or update was interrupted).")
162 Возвращает FText()
```

<a id="sym-151024"></a>

## FGitSourceControlState::GetFilename

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 165 · function

```
const FString & FGitSourceControlState::GetFilename() const
```

Границы Ctags · строки 165–168

```
167 Возвращает LocalFilename
```

<a id="sym-151025"></a>

## FGitSourceControlState::GetTimeStamp

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 170 · function

```
const FDateTime & FGitSourceControlState::GetTimeStamp() const
```

Границы Ctags · строки 170–173

```
172 Возвращает TimeStamp
```

<a id="sym-151026"></a>

## FGitSourceControlState::CanCheckIn

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 176 · function

```
bool FGitSourceControlState::CanCheckIn() const
```

AST · строки 176–183

```
178 Возвращает WorkingCopyState == EWorkingCopyState::Added || WorkingCopyState == EWorkingCopyState::Deleted || WorkingCopyState == EWorkingCopyState::Missing || WorkingCopyState == EWorkingCopyState::Modified || WorkingCopyState == EWorkingCopyState::Renamed
```

<a id="sym-151027"></a>

## FGitSourceControlState::CanCheckout

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 185 · function

```
bool FGitSourceControlState::CanCheckout() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 185–188

```
187 Возвращает false
```

<a id="sym-151028"></a>

## FGitSourceControlState::IsCheckedOut

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 190 · function

```
bool FGitSourceControlState::IsCheckedOut() const
```

Возвращает результат IsSourceControlled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает IsSourceControlled()
```

<a id="sym-151029"></a>

## FGitSourceControlState::IsCheckedOutOther

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 195 · function

```
bool FGitSourceControlState::IsCheckedOutOther(FString * Who) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 195–198

```
197 Возвращает false
```

<a id="sym-151030"></a>

## FGitSourceControlState::IsCurrent

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 200 · function

```
bool FGitSourceControlState::IsCurrent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 200–203

```
202 Возвращает true
```

<a id="sym-151031"></a>

## FGitSourceControlState::IsSourceControlled

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 205 · function

```
bool FGitSourceControlState::IsSourceControlled() const
```

AST · строки 205–208

```
207 Возвращает WorkingCopyState != EWorkingCopyState::NotControlled && WorkingCopyState != EWorkingCopyState::Ignored && WorkingCopyState != EWorkingCopyState::Unknown
```

<a id="sym-151032"></a>

## FGitSourceControlState::IsAdded

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 210 · function

```
bool FGitSourceControlState::IsAdded() const
```

Результат определяет оператор == для левого операнда WorkingCopyState и правого операнда EWorkingCopyState::Added.

AST · строки 210–213

```
212 Возвращает WorkingCopyState == EWorkingCopyState::Added
```

<a id="sym-151033"></a>

## FGitSourceControlState::IsDeleted

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 215 · function

```
bool FGitSourceControlState::IsDeleted() const
```

AST · строки 215–218

```
217 Возвращает WorkingCopyState == EWorkingCopyState::Deleted || WorkingCopyState == EWorkingCopyState::Missing
```

<a id="sym-151034"></a>

## FGitSourceControlState::IsIgnored

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 220 · function

```
bool FGitSourceControlState::IsIgnored() const
```

Результат определяет оператор == для левого операнда WorkingCopyState и правого операнда EWorkingCopyState::Ignored.

AST · строки 220–223

```
222 Возвращает WorkingCopyState == EWorkingCopyState::Ignored
```

<a id="sym-151035"></a>

## FGitSourceControlState::CanEdit

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 225 · function

```
bool FGitSourceControlState::CanEdit() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 225–228

```
227 Возвращает true
```

<a id="sym-151036"></a>

## FGitSourceControlState::CanDelete

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 230 · function

```
bool FGitSourceControlState::CanDelete() const
```

AST · строки 230–233

```
232 Возвращает IsSourceControlled() && IsCurrent()
```

<a id="sym-151037"></a>

## FGitSourceControlState::IsUnknown

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 235 · function

```
bool FGitSourceControlState::IsUnknown() const
```

Результат определяет оператор == для левого операнда WorkingCopyState и правого операнда EWorkingCopyState::Unknown.

AST · строки 235–238

```
237 Возвращает WorkingCopyState == EWorkingCopyState::Unknown
```

<a id="sym-151038"></a>

## FGitSourceControlState::IsModified

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 240 · function

```
bool FGitSourceControlState::IsModified() const
```

AST · строки 240–261

```
254 Возвращает WorkingCopyState == EWorkingCopyState::Added || WorkingCopyState == EWorkingCopyState::Deleted || WorkingCopyState == EWorkingCopyState::Modified || WorkingCopyState == EWorkingCopyState::Renamed || WorkingCopyState == EWorkingCopyState::Copied || WorkingCopyState == EWorkingCopyState::Conflicted || WorkingCopyState == EWorkingCopyState::Missing
```

<a id="sym-151039"></a>

## FGitSourceControlState::CanAdd

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 264 · function

```
bool FGitSourceControlState::CanAdd() const
```

Результат определяет оператор == для левого операнда WorkingCopyState и правого операнда EWorkingCopyState::NotControlled.

AST · строки 264–267

```
266 Возвращает WorkingCopyState == EWorkingCopyState::NotControlled
```

<a id="sym-151040"></a>

## FGitSourceControlState::IsConflicted

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 269 · function

```
bool FGitSourceControlState::IsConflicted() const
```

Результат определяет оператор == для левого операнда WorkingCopyState и правого операнда EWorkingCopyState::Conflicted.

AST · строки 269–272

```
271 Возвращает WorkingCopyState == EWorkingCopyState::Conflicted
```

<a id="sym-151041"></a>

## FGitSourceControlState::CanRevert

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.cpp, строка 274 · function

```
bool FGitSourceControlState::CanRevert() const
```

Возвращает результат CanCheckIn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает CanCheckIn()
```

<a id="sym-151042"></a>

## FGitSourceControlState::FGitSourceControlState

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 28 · function

```
FGitSourceControlState::FGitSourceControlState(const FString & InLocalFilename)
```

AST · строки 28–33

```
29 Инициализирует — : LocalFilename(InLocalFilename) , WorkingCopyState(EWorkingCopyState::Unknown) , TimeStamp(0)
32 Пустое тело функции.
```

<a id="sym-151043"></a>

## FGitSourceControlState::FGitSourceControlState

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 35 · prototype

```
FGitSourceControlState::FGitSourceControlState(const FGitSourceControlState & Other)
```

[Разбор связанной реализации](symbols-0152.md#sym-151011)

<a id="sym-151044"></a>

## FGitSourceControlState::FGitSourceControlState

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 36 · prototype

```
FGitSourceControlState::FGitSourceControlState(FGitSourceControlState && Other)
```

[Разбор связанной реализации](symbols-0152.md#sym-151012)

<a id="sym-151045"></a>

## FGitSourceControlState::operator =

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 37 · prototype

```
FGitSourceControlState & FGitSourceControlState::operator =(const FGitSourceControlState & Other)
```

[Разбор связанной реализации](symbols-0152.md#sym-151013)

<a id="sym-151046"></a>

## FGitSourceControlState::operator =

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 38 · prototype

```
FGitSourceControlState & FGitSourceControlState::operator =(FGitSourceControlState && Other)
```

[Разбор связанной реализации](symbols-0152.md#sym-151014)

<a id="sym-151047"></a>

## FGitSourceControlState::GetHistorySize

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 41 · prototype

```
int32 FGitSourceControlState::GetHistorySize() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151015)

Комментарий исходника

```
ISourceControlState interface
```

<a id="sym-151048"></a>

## FGitSourceControlState::GetHistoryItem

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 42 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FGitSourceControlState::GetHistoryItem(int32 HistoryIndex) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151016)

<a id="sym-151049"></a>

## FGitSourceControlState::FindHistoryRevision

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 43 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FGitSourceControlState::FindHistoryRevision(int32 RevisionNumber) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151017)

<a id="sym-151050"></a>

## FGitSourceControlState::FindHistoryRevision

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 44 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FGitSourceControlState::FindHistoryRevision(const FString & InRevision) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151018)

<a id="sym-151051"></a>

## FGitSourceControlState::GetCurrentRevision

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 45 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FGitSourceControlState::GetCurrentRevision() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151019)

<a id="sym-151052"></a>

## FGitSourceControlState::GetResolveInfo

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 46 · prototype

```
FResolveInfo FGitSourceControlState::GetResolveInfo() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151020)

<a id="sym-151053"></a>

## FGitSourceControlState::GetIcon

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 48 · prototype

```
FSlateIcon FGitSourceControlState::GetIcon() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151021)

<a id="sym-151054"></a>

## FGitSourceControlState::GetDisplayName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 50 · prototype

```
FText FGitSourceControlState::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151022)

<a id="sym-151055"></a>

## FGitSourceControlState::GetDisplayTooltip

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 51 · prototype

```
FText FGitSourceControlState::GetDisplayTooltip() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151023)

<a id="sym-151056"></a>

## FGitSourceControlState::GetFilename

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 52 · prototype

```
const FString & FGitSourceControlState::GetFilename() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151024)

<a id="sym-151057"></a>

## FGitSourceControlState::GetTimeStamp

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 53 · prototype

```
const FDateTime & FGitSourceControlState::GetTimeStamp() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151025)

<a id="sym-151058"></a>

## FGitSourceControlState::CanCheckIn

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 54 · prototype

```
bool FGitSourceControlState::CanCheckIn() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151026)

<a id="sym-151059"></a>

## FGitSourceControlState::CanCheckout

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 55 · prototype

```
bool FGitSourceControlState::CanCheckout() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151027)

<a id="sym-151060"></a>

## FGitSourceControlState::IsCheckedOut

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 56 · prototype

```
bool FGitSourceControlState::IsCheckedOut() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151028)

<a id="sym-151061"></a>

## FGitSourceControlState::IsCheckedOutOther

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 57 · prototype

```
bool FGitSourceControlState::IsCheckedOutOther(FString * Who=nullptr) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151029)

<a id="sym-151062"></a>

## FGitSourceControlState::IsCheckedOutInOtherBranch

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 58 · function

```
bool FGitSourceControlState::IsCheckedOutInOtherBranch(const FString & CurrentBranch=FString ()) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-151063"></a>

## FGitSourceControlState::IsModifiedInOtherBranch

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 59 · function

```
bool FGitSourceControlState::IsModifiedInOtherBranch(const FString & CurrentBranch=FString ()) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-151064"></a>

## FGitSourceControlState::IsCheckedOutOrModifiedInOtherBranch

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 60 · function

```
bool FGitSourceControlState::IsCheckedOutOrModifiedInOtherBranch(const FString & CurrentBranch=FString ()) const
```

AST · строки 60–60

```
60 Возвращает IsCheckedOutInOtherBranch(CurrentBranch) || IsModifiedInOtherBranch(CurrentBranch)
```

<a id="sym-151065"></a>

## FGitSourceControlState::GetCheckedOutBranches

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 61 · function

```
TArray<FString> FGitSourceControlState::GetCheckedOutBranches() const
```

AST · строки 61–61

```
61 Возвращает TArray<FString>()
```

<a id="sym-151066"></a>

## FGitSourceControlState::GetOtherUserBranchCheckedOuts

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 62 · function

```
FString FGitSourceControlState::GetOtherUserBranchCheckedOuts() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает FString()
```

<a id="sym-151067"></a>

## FGitSourceControlState::GetOtherBranchHeadModification

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 63 · function

```
bool FGitSourceControlState::GetOtherBranchHeadModification(FString & HeadBranchOut,FString & ActionOut,int32 & HeadChangeListOut) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-151068"></a>

## FGitSourceControlState::IsCurrent

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 64 · prototype

```
bool FGitSourceControlState::IsCurrent() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151030)

<a id="sym-151069"></a>

## FGitSourceControlState::IsSourceControlled

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 65 · prototype

```
bool FGitSourceControlState::IsSourceControlled() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151031)

<a id="sym-151070"></a>

## FGitSourceControlState::IsAdded

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 66 · prototype

```
bool FGitSourceControlState::IsAdded() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151032)

<a id="sym-151071"></a>

## FGitSourceControlState::IsDeleted

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 67 · prototype

```
bool FGitSourceControlState::IsDeleted() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151033)

<a id="sym-151072"></a>

## FGitSourceControlState::IsIgnored

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 68 · prototype

```
bool FGitSourceControlState::IsIgnored() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151034)

<a id="sym-151073"></a>

## FGitSourceControlState::CanEdit

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 69 · prototype

```
bool FGitSourceControlState::CanEdit() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151035)

<a id="sym-151074"></a>

## FGitSourceControlState::IsUnknown

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 70 · prototype

```
bool FGitSourceControlState::IsUnknown() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151037)

<a id="sym-151075"></a>

## FGitSourceControlState::IsModified

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 71 · prototype

```
bool FGitSourceControlState::IsModified() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151038)

<a id="sym-151076"></a>

## FGitSourceControlState::CanAdd

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 72 · prototype

```
bool FGitSourceControlState::CanAdd() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151039)

<a id="sym-151077"></a>

## FGitSourceControlState::CanDelete

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 73 · prototype

```
bool FGitSourceControlState::CanDelete() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151036)

<a id="sym-151078"></a>

## FGitSourceControlState::IsConflicted

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 74 · prototype

```
bool FGitSourceControlState::IsConflicted() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151040)

<a id="sym-151079"></a>

## FGitSourceControlState::CanRevert

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlState.h, строка 75 · prototype

```
bool FGitSourceControlState::CanRevert() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151041)

<a id="sym-151080"></a>

## FGitScopedTempFile::FGitScopedTempFile

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 29 · function

```
FGitScopedTempFile::FGitScopedTempFile(const FText & InText)
```

AST · строки 29–36

```
31 Записывает в Filename значение FPaths::CreateTempFilename(*FPaths::ProjectLogDir(), TEXT("Git-Temp"), TEXT(".txt"))
32 Если (!FFileHelper::SaveStringToFile(InText.ToString(), *Filename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
34   Вызывает UE_LOGF(LogSourceControl, Error, "Failed to write to temp file: %ls", *Filename)
```

<a id="sym-151081"></a>

## FGitScopedTempFile::~FGitScopedTempFile

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 38 · function

```
FGitScopedTempFile::~FGitScopedTempFile()
```

AST · строки 38–47

```
40 Если (FPaths::FileExists(Filename))
42   Если (!FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*Filename))
44     Вызывает UE_LOGF(LogSourceControl, Error, "Failed to delete temp file: %ls", *Filename)
```

<a id="sym-151082"></a>

## FGitScopedTempFile::GetFilename

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 49 · function

```
const FString & FGitScopedTempFile::GetFilename() const
```

Границы Ctags · строки 49–52

```
51 Возвращает Filename
```

<a id="sym-151083"></a>

## GitSourceControlUtils::RunCommandInternalRaw

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 59 · function

```
bool GitSourceControlUtils::RunCommandInternalRaw(const FString & InCommand,const FString & InPathToGitBinary,const FString & InRepositoryRoot,const TArray<FString> & InParameters,const TArray<FString> & InFiles,FString & OutResults,FString & OutErrors)
```

AST · строки 59–159

```
61 Объявляет — int32 ReturnCode = 0;
62 Объявляет — FString FullCommand;
63 Объявляет — FString LogableCommand;
65 Если (!InRepositoryRoot.IsEmpty())
67   Объявляет — FString RepositoryRoot = InRepositoryRoot;
70   Если ( (InFiles.Num() > 0) && !FPaths::IsRelative(InFiles[0]) && !InFiles[0].StartsWith(InRepositoryRoot) )
73     Объявляет — FString DestinationRepositoryRoot;
74     Если (FindRootDirectory(FPaths::GetPath(InFiles[0]), DestinationRepositoryRoot))
76       Записывает в RepositoryRoot значение DestinationRepositoryRoot
81   Записывает в FullCommand значение TEXT("-C \"")
82   Обновляет FullCommand операцией += с RepositoryRoot
83   Обновляет FullCommand операцией += с TEXT("\" ")
86 Обновляет LogableCommand операцией += с InCommand
89 Перебор — for(const auto& Parameter : InParameters)
91   Обновляет LogableCommand операцией += с TEXT(" ")
92   Обновляет LogableCommand операцией += с Parameter
94 Перебор — for(const auto& File : InFiles)
96   Обновляет LogableCommand операцией += с TEXT(" \"")
97   Обновляет LogableCommand операцией += с File
98   Обновляет LogableCommand операцией += с TEXT("\"")
102 Обновляет FullCommand операцией += с LogableCommand
104 Ветка препроцессора — #if UE_BUILD_DEBUG
105   Вызывает UE_LOGF(LogSourceControl, Log, "RunCommandInternalRaw: 'git %ls'", *LogableCommand)
108 Объявляет — FString PathToGitOrEnvBinary = InPathToGitBinary;
109 Ветка препроцессора — #if PLATFORM_MAC
111   Объявляет — FString PathEnv = FPlatformMisc::GetEnvironmentVariable(TEXT("PATH"));
112   Объявляет — FString GitInstallPath = FPaths::GetPath(InPathToGitBinary);
114   Объявляет — TArray<FString> PathArray;
115   Вызывает PathEnv.ParseIntoArray(PathArray, FPlatformMisc::GetPathVarDelimiter())
116   Объявляет — bool bHasGitInstallPath = false;
117   Перебор — for (auto Path : PathArray)
119     Если (GitInstallPath.Equals(Path, ESearchCase::CaseSensitive))
121       Записывает в bHasGitInstallPath значение true
122       Выходит из ближайшего цикла или switch — break;
126   Если (!bHasGitInstallPath)
128     Записывает в PathToGitOrEnvBinary значение FString("/usr/bin/env")
129     Записывает в FullCommand значение FString::Printf(TEXT("PATH=\"%s%s%s\" \"%s\" %s"), *GitInstallPath, FPlatformMisc::GetPathVarDelimiter(), *PathEnv, *InPathToGitBinary, *FullCommand)
132 Вызывает FPlatformProcess::ExecProcess(*PathToGitOrEnvBinary, *FullCommand, &ReturnCode, &OutResults, &OutErrors)
134 Ветка препроцессора — #if UE_BUILD_DEBUG
136   Если (OutResults.IsEmpty())
138     Вызывает UE_LOGF(LogSourceControl, Log, "RunCommandInternalRaw: 'OutResults=n/a'")
140   Иначе
142     Вызывает UE_LOGF(LogSourceControl, Log, "RunCommandInternalRaw(%ls): OutResults=\n%ls", *InCommand, *OutResults)
145   Если (ReturnCode != 0)
147     Если (OutErrors.IsEmpty())
149       Вызывает UE_LOGF(LogSourceControl, Warning, "RunCommandInternalRaw: 'OutErrors=n/a'")
151     Иначе
153       Вызывает UE_LOGF(LogSourceControl, Warning, "RunCommandInternalRaw(%ls): OutErrors=\n%ls", *InCommand, *OutErrors)
158 Возвращает ReturnCode == 0
```

<a id="sym-151084"></a>

## GitSourceControlUtils::RunCommandInternal

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 162 · function

```
bool GitSourceControlUtils::RunCommandInternal(const FString & InCommand,const FString & InPathToGitBinary,const FString & InRepositoryRoot,const TArray<FString> & InParameters,const TArray<FString> & InFiles,TArray<FString> & OutResults,TArray<FString> & OutErrorMessages)
```

AST · строки 162–173

```
164 Объявляет — bool bResult;
165 Объявляет — FString Results;
166 Объявляет — FString Errors;
168 Записывает в bResult значение RunCommandInternalRaw(InCommand, InPathToGitBinary, InRepositoryRoot, InParameters, InFiles, Results, Errors)
169 Вызывает Results.ParseIntoArray(OutResults, TEXT("\n"), true)
170 Вызывает Errors.ParseIntoArray(OutErrorMessages, TEXT("\n"), true)
172 Возвращает bResult
```

<a id="sym-151085"></a>

## GitSourceControlUtils::FindGitBinaryPath

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 175 · function

```
FString GitSourceControlUtils::FindGitBinaryPath()
```

AST с фрагментами · строки 175–346

```
177 Ветка препроцессора — #if PLATFORM_WINDOWS
183   Объявляет — FString GitBinaryPath(TEXT("C:/Program Files/Git/bin/git.exe"));
184   Объявляет — bool bFound = CheckGitAvailability(GitBinaryPath);
185   Если (!bFound)
188     Записывает в GitBinaryPath значение TEXT("C:/Program Files (x86)/Git/bin/git.exe")
189     Записывает в bFound значение CheckGitAvailability(GitBinaryPath)
191   Если (!bFound)
194     Объявляет — FString AppDataLocalPath = FPlatformMisc::GetEnvironmentVariable(TEXT("LOCALAPPDATA"));
195     Записывает в GitBinaryPath значение FString::Printf(TEXT("%s/Programs/Git/cmd/git.exe"), *AppDataLocalPath)
196     Записывает в bFound значение CheckGitAvailability(GitBinaryPath)
200   Если (!bFound)
202     Записывает в GitBinaryPath значение TEXT("C:/Program Files (x86)/SmartGit/git/bin/git.exe")
203     Записывает в bFound значение CheckGitAvailability(GitBinaryPath)
204     Если (!bFound)
207       Записывает в GitBinaryPath значение TEXT("C:/Program Files (x86)/SmartGit/bin/git.exe")
208       Записывает в bFound значение CheckGitAvailability(GitBinaryPath)
213   Если (!bFound)
216     Объявляет — FString AppDataLocalPath = FPlatformMisc::GetEnvironmentVariable(TEXT("LOCALAPPDATA"));
217     Записывает в GitBinaryPath значение FString::Printf(TEXT("%s/Atlassian/SourceTree/git_local/bin/git.exe"), *AppDataLocalPath)
218     Записывает в bFound значение CheckGitAvailability(GitBinaryPath)
222   Если (!bFound)
226     Объявляет — FString AppDataLocalPath = FPlatformMisc::GetEnvironmentVariable(TEXT("LOCALAPPDATA"));
227     Объявляет — FString SearchPath = FString::Printf(TEXT("%s/GitHub/PortableGit_*"), *AppDataLocalPath);
228     Объявляет — TArray<FString> PortableGitFolders;
229     Вызывает IFileManager::Get().FindFiles(PortableGitFolders, *SearchPath, false, true)
230     Если (PortableGitFolders.Num() > 0)
233       Записывает в GitBinaryPath значение FString::Printf(TEXT("%s/GitHub/%s/cmd/git.exe"), *AppDataLocalPath, *(PortableGitFolders.Last()))
234       Записывает в bFound значение CheckGitAvailability(GitBinaryPath)
235       Если (!bFound)
238         Записывает в GitBinaryPath значение FString::Printf(TEXT("%s/GitHub/%s/bin/git.exe"), *AppDataLocalPath, *(PortableGitFolders.Last()))
239         Записывает в bFound значение CheckGitAvailability(GitBinaryPath)
245   Если (!bFound)
247     Записывает в GitBinaryPath значение TEXT("C:/Program Files (x86)/fournova/Tower/vendor/Git/bin/git.exe")
248     Записывает в bFound значение CheckGitAvailability(GitBinaryPath)
251   Ветка препроцессора — #elif PLATFORM_MAC
253     Объявляет — FString GitBinaryPath = TEXT("/usr/local/git/bin/git");
254     Объявляет — bool bFound = CheckGitAvailability(GitBinaryPath);
257     Если (!bFound)
259       Записывает в GitBinaryPath значение TEXT("/usr/local/bin/git")
260       Записывает в bFound значение CheckGitAvailability(GitBinaryPath)
264     Если (!bFound)
266       Записывает в GitBinaryPath значение TEXT("/opt/local/bin/git")
267       Записывает в bFound значение CheckGitAvailability(GitBinaryPath)
271     Если (!bFound)
273       Записывает в GitBinaryPath значение TEXT("/usr/bin/git")
274       Записывает в bFound значение CheckGitAvailability(GitBinaryPath)
278     Операция — SCOPED_AUTORELEASE_POOL
279     Объявляет — NSWorkspace* SharedWorkspace = [NSWorkspace sharedWorkspace];
282     Если (!bFound)
284       Объявляет — NSURL* AppURL = [SharedWorkspace URLForApplicationWithBundleIdentifier:@"com.syntevo.smartgit"];
285       Если (AppURL != nullptr)
287         Объявляет — NSBundle* Bundle = [NSBundle bundleWithURL:AppURL]; GitBinaryPath = FString::Printf(TEXT("%s/git/bin/git"), *FString([Bundle resourcePath]));
289         Записывает в bFound значение CheckGitAvailability(GitBinaryPath)
294     Если (!bFound)
296       Объявляет — NSURL* AppURL = [SharedWorkspace URLForApplicationWithBundleIdentifier:@"com.torusknot.SourceTreeNotMAS"];
297       Если (AppURL != nullptr)
299         Объявляет — NSBundle* Bundle = [NSBundle bundleWithURL:AppURL]; GitBinaryPath = FString::Printf(TEXT("%s/git_local/bin/git"), *FString([Bundle resourcePath]));
301         Записывает в bFound значение CheckGitAvailability(GitBinaryPath)
306     Если (!bFound)
308       Объявляет — NSURL* AppURL = [SharedWorkspace URLForApplicationWithBundleIdentifier:@"com.github.GitHubClient"];
309       Если (AppURL != nullptr)
311         Объявляет — NSBundle* Bundle = [NSBundle bundleWithURL:AppURL]; GitBinaryPath = FString::Printf(TEXT("%s/app/git/bin/git"), *FString([Bundle resourcePath]));
313         Записывает в bFound значение CheckGitAvailability(GitBinaryPath)
318     Если (!bFound)
320       Объявляет — NSURL* AppURL = [SharedWorkspace URLForApplicationWithBundleIdentifier:@"com.fournova.Tower2"];
321       Если (AppURL != nullptr)
323         Объявляет — NSBundle* Bundle = [NSBundle bundleWithURL:AppURL]; GitBinaryPath = FString::Printf(TEXT("%s/git/bin/git"), *FString([Bundle resourcePath]));
325         Записывает в bFound значение CheckGitAvailability(GitBinaryPath)
330     Ветка препроцессора — #else
331       Объявляет — FString GitBinaryPath = TEXT("/usr/bin/git");
332       Объявляет — bool bFound = CheckGitAvailability(GitBinaryPath);
335 Если (bFound)
337   Вызывает FPaths::MakePlatformFilename(GitBinaryPath)
339 Иначе
342   Вызывает GitBinaryPath.Empty()
345 Возвращает GitBinaryPath
```

<a id="sym-151086"></a>

## GitSourceControlUtils::CheckGitAvailability

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 348 · function

```
bool GitSourceControlUtils::CheckGitAvailability(const FString & InPathToGitBinary,FGitVersion * OutVersion)
```

AST · строки 348–380

```
350 Ветка препроцессора — #if PLATFORM_WINDOWS
351   Объявляет — const TCHAR* GitExecutableSuffix = TEXT("git.exe");
352   Ветка препроцессора — #else
353     Объявляет — const TCHAR* GitExecutableSuffix = TEXT("git");
357 Если ( !InPathToGitBinary.EndsWith(GitExecutableSuffix) )
359   Возвращает false
362 Объявляет — FString InfoMessages;
363 Объявляет — FString ErrorMessages;
364 Объявляет — bool bGitAvailable = RunCommandInternalRaw(TEXT("version"), InPathToGitBinary, FString(), TArray<FString>(), TArray<FString>(), InfoMessages, ErrorMessages);
365 Если (bGitAvailable)
367   Если (!InfoMessages.Contains("git"))
369     Записывает в bGitAvailable значение false
371   Иначе
371     Если (OutVersion)
373       Вызывает ParseGitVersion(InfoMessages, OutVersion)
374       Вызывает FindGitCapabilities(InPathToGitBinary, OutVersion)
375       Вызывает FindGitLfsCapabilities(InPathToGitBinary, OutVersion)
379 Возвращает bGitAvailable
```

<a id="sym-151087"></a>

## GitSourceControlUtils::ParseGitVersion

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 382 · function

```
void GitSourceControlUtils::ParseGitVersion(const FString & InVersionString,FGitVersion * OutVersion)
```

AST · строки 382–404

```
385 Объявляет — TArray<FString> TokenizedString;
386 Вызывает InVersionString.ParseIntoArrayWS(TokenizedString)
389 Объявляет — const FString* TokenVersionStringPtr = TokenizedString.FindByPredicate([](FString& s) { return TChar<TCHAR>::IsDigit(s[0]); });
390 Если (TokenVersionStringPtr)
393   Объявляет — TArray<FString> ParsedVersionString;
394   Вызывает TokenVersionStringPtr->ParseIntoArray(ParsedVersionString, TEXT("."))
395   Если (ParsedVersionString.Num() >= 2)
397     Если (ParsedVersionString[0].IsNumeric() && ParsedVersionString[1].IsNumeric())
399       Записывает в OutVersion->Major значение FCString::Atoi(*ParsedVersionString[0])
400       Записывает в OutVersion->Minor значение FCString::Atoi(*ParsedVersionString[1])
```

<a id="sym-151088"></a>

## GitSourceControlUtils::ParseGitVersion::__anondd838ff70102

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 389 · function

```
GitSourceControlUtils::ParseGitVersion::__anondd838ff70102(FString& s)
```

Лямбда AST · строки 389–389

```
389 Захват лямбды — []
389 Возвращает TChar<TCHAR>::IsDigit(s[0])
```

<a id="sym-151089"></a>

## GitSourceControlUtils::FindGitCapabilities

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 406 · function

```
void GitSourceControlUtils::FindGitCapabilities(const FString & InPathToGitBinary,FGitVersion * OutVersion)
```

AST · строки 406–415

```
408 Объявляет — FString InfoMessages;
409 Объявляет — FString ErrorMessages;
410 Вызывает RunCommandInternalRaw(TEXT("cat-file -h"), InPathToGitBinary, FString(), TArray<FString>(), TArray<FString>(), InfoMessages, ErrorMessages)
411 Если (InfoMessages.Contains("--filters"))
413   Записывает в OutVersion->bHasCatFileWithFilters значение true
```

<a id="sym-151090"></a>

## GitSourceControlUtils::FindGitLfsCapabilities

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 417 · function

```
void GitSourceControlUtils::FindGitLfsCapabilities(const FString & InPathToGitBinary,FGitVersion * OutVersion)
```

AST · строки 417–431

```
419 Объявляет — FString InfoMessages;
420 Объявляет — FString ErrorMessages;
421 Объявляет — bool bGitLfsAvailable = RunCommandInternalRaw(TEXT("lfs version"), InPathToGitBinary, FString(), TArray<FString>(), TArray<FString>(), InfoMessages, ErrorMessages);
422 Если (bGitLfsAvailable)
424   Записывает в OutVersion->bHasGitLfs значение true
426   Если (0 <= InfoMessages.Compare(TEXT("git-lfs/2.0.0")))
428     Записывает в OutVersion->bHasGitLfsLocking значение true
```

<a id="sym-151091"></a>

## GitSourceControlUtils::FindRootDirectory

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 434 · function

```
bool GitSourceControlUtils::FindRootDirectory(const FString & InPath,FString & OutRepositoryRoot)
```

AST · строки 434–476

```
436 Объявляет — bool bFound = false;
437 Объявляет — FString PathToGitSubdirectory;
438 Записывает в OutRepositoryRoot значение InPath
440 Объявляет — auto TrimTrailing = [](FString& Str, const TCHAR Char) { int32 Len = Str.Len(); while(Len && Str[Len - 1] == Char) { Str.LeftChopInline(1); Len = Str.Len(); } };
450 Вызывает TrimTrailing(OutRepositoryRoot, '\\')
451 Вызывает TrimTrailing(OutRepositoryRoot, '/')
453 Цикл с условием — while(!bFound && !OutRepositoryRoot.IsEmpty())
456   Записывает в PathToGitSubdirectory значение OutRepositoryRoot / TEXT(".git")
457   Записывает в bFound значение IFileManager::Get().DirectoryExists(*PathToGitSubdirectory) || IFileManager::Get().FileExists(*PathToGitSubdirectory)
458   Если (!bFound)
460     Объявляет — int32 LastSlashIndex;
461     Если (OutRepositoryRoot.FindLastChar('/', LastSlashIndex))
463       Вызывает OutRepositoryRoot.LeftInline(LastSlashIndex)
465     Иначе
467       Вызывает OutRepositoryRoot.Empty()
471 Если (!bFound)
473   Записывает в OutRepositoryRoot значение InPath
475 Возвращает bFound
```

<a id="sym-151092"></a>

## GitSourceControlUtils::FindRootDirectory::__anondd838ff70202

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 441 · function

```
GitSourceControlUtils::FindRootDirectory::__anondd838ff70202(FString& Str, const TCHAR Char)
```

Лямбда AST · строки 441–448

```
440 Захват лямбды — []
442 Объявляет — int32 Len = Str.Len();
443 Цикл с условием — while(Len && Str[Len - 1] == Char)
445   Вызывает Str.LeftChopInline(1)
446   Записывает в Len значение Str.Len()
```

<a id="sym-151093"></a>

## GitSourceControlUtils::GetUserConfig

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 478 · function

```
void GitSourceControlUtils::GetUserConfig(const FString & InPathToGitBinary,const FString & InRepositoryRoot,FString & OutUserName,FString & OutUserEmail)
```

AST · строки 478–499

```
480 Объявляет — bool bResults;
481 Объявляет — TArray<FString> InfoMessages;
482 Объявляет — TArray<FString> ErrorMessages;
483 Объявляет — TArray<FString> Parameters;
484 Вызывает Parameters.Add(TEXT("user.name"))
485 Записывает в bResults значение RunCommandInternal(TEXT("config"), InPathToGitBinary, InRepositoryRoot, Parameters, TArray<FString>(), InfoMessages, ErrorMessages)
486 Если (bResults && InfoMessages.Num() > 0)
488   Записывает в OutUserName значение InfoMessages[0]
491 Вызывает Parameters.Reset()
492 Вызывает Parameters.Add(TEXT("user.email"))
493 Вызывает InfoMessages.Reset()
494 Обновляет bResults операцией &= с RunCommandInternal(TEXT("config"), InPathToGitBinary, InRepositoryRoot, Parameters, TArray<FString>(), InfoMessages, ErrorMessages)
495 Если (bResults && InfoMessages.Num() > 0)
497   Записывает в OutUserEmail значение InfoMessages[0]
```

<a id="sym-151094"></a>

## GitSourceControlUtils::GetBranchName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 501 · function

```
bool GitSourceControlUtils::GetBranchName(const FString & InPathToGitBinary,const FString & InRepositoryRoot,FString & OutBranchName)
```

AST · строки 501–533

```
503 Объявляет — bool bResults;
504 Объявляет — TArray<FString> InfoMessages;
505 Объявляет — TArray<FString> ErrorMessages;
506 Объявляет — TArray<FString> Parameters;
507 Вызывает Parameters.Add(TEXT("--short"))
508 Вызывает Parameters.Add(TEXT("--quiet"))
509 Вызывает Parameters.Add(TEXT("HEAD"))
510 Записывает в bResults значение RunCommandInternal(TEXT("symbolic-ref"), InPathToGitBinary, InRepositoryRoot, Parameters, TArray<FString>(), InfoMessages, ErrorMessages)
511 Если (bResults && InfoMessages.Num() > 0)
513   Записывает в OutBranchName значение InfoMessages[0]
515 Иначе
517   Вызывает Parameters.Reset()
518   Вызывает Parameters.Add(TEXT("-1"))
519   Вызывает Parameters.Add(TEXT("--format=\"%h\""))
520   Записывает в bResults значение RunCommandInternal(TEXT("log"), InPathToGitBinary, InRepositoryRoot, Parameters, TArray<FString>(), InfoMessages, ErrorMessages)
521   Если (bResults && InfoMessages.Num() > 0)
523     Записывает в OutBranchName значение "HEAD detached at "
524     Обновляет OutBranchName операцией += с InfoMessages[0]
526   Иначе
528     Записывает в bResults значение false
532 Возвращает bResults
```

<a id="sym-151095"></a>

## GitSourceControlUtils::GetRemoteUrl

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 535 · function

```
bool GitSourceControlUtils::GetRemoteUrl(const FString & InPathToGitBinary,const FString & InRepositoryRoot,FString & OutRemoteUrl)
```

AST · строки 535–549

```
537 Объявляет — TArray<FString> InfoMessages;
538 Объявляет — TArray<FString> ErrorMessages;
539 Объявляет — TArray<FString> Parameters;
540 Вызывает Parameters.Add(TEXT("get-url"))
541 Вызывает Parameters.Add(TEXT("origin"))
542 Объявляет — const bool bResults = RunCommandInternal(TEXT("remote"), InPathToGitBinary, InRepositoryRoot, Parameters, TArray<FString>(), InfoMessages, ErrorMessages);
543 Если (bResults && InfoMessages.Num() > 0)
545   Записывает в OutRemoteUrl значение InfoMessages[0]
548 Возвращает bResults
```

<a id="sym-151096"></a>

## GitSourceControlUtils::RunCommand

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 551 · function

```
bool GitSourceControlUtils::RunCommand(const FString & InCommand,const FString & InPathToGitBinary,const FString & InRepositoryRoot,const TArray<FString> & InParameters,const TArray<FString> & InFiles,TArray<FString> & OutResults,TArray<FString> & OutErrorMessages)
```

AST · строки 551–580

```
553 Объявляет — bool bResult = true;
555 Если (InFiles.Num() > GitSourceControlConstants::MaxFilesPerBatch)
558   Объявляет — int32 FileCount = 0;
559   Цикл с условием — while(FileCount < InFiles.Num())
561     Объявляет — TArray<FString> FilesInBatch;
562     Цикл — for(int32 FileIndex = 0; FileCount < InFiles.Num() && FileIndex < GitSourceControlConstants::MaxFilesPerBatch; FileIndex++, FileCount++)
564       Вызывает FilesInBatch.Add(InFiles[FileCount])
567     Объявляет — TArray<FString> BatchResults;
568     Объявляет — TArray<FString> BatchErrors;
569     Обновляет bResult операцией &= с RunCommandInternal(InCommand, InPathToGitBinary, InRepositoryRoot, InParameters, FilesInBatch, BatchResults, BatchErrors)
570     Обновляет OutResults операцией += с BatchResults
571     Обновляет OutErrorMessages операцией += с BatchErrors
574 Иначе
576   Обновляет bResult операцией &= с RunCommandInternal(InCommand, InPathToGitBinary, InRepositoryRoot, InParameters, InFiles, OutResults, OutErrorMessages)
579 Возвращает bResult
```

<a id="sym-151097"></a>

## GitSourceControlUtils::RunCommit

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 583 · function

```
bool GitSourceControlUtils::RunCommit(const FString & InPathToGitBinary,const FString & InRepositoryRoot,const TArray<FString> & InParameters,const TArray<FString> & InFiles,TArray<FString> & OutResults,TArray<FString> & OutErrorMessages)
```

AST · строки 583–629

```
585 Объявляет — bool bResult = true;
587 Если (InFiles.Num() > GitSourceControlConstants::MaxFilesPerBatch)
590   Объявляет — int32 FileCount = 0;
592   Объявляет — TArray<FString> FilesInBatch;
593   Цикл — for(int32 FileIndex = 0; FileIndex < GitSourceControlConstants::MaxFilesPerBatch; FileIndex++, FileCount++)
595     Вызывает FilesInBatch.Add(InFiles[FileCount])
598   Обновляет bResult операцией &= с RunCommandInternal(TEXT("commit"), InPathToGitBinary, InRepositoryRoot, InParameters, FilesInBatch, OutResults, OutErrorMessages)
601   Объявляет — TArray<FString> Parameters;
602   Перебор — for(const auto& Parameter : InParameters)
604     Вызывает Parameters.Add(Parameter)
606   Вызывает Parameters.Add(TEXT("--amend"))
608   Цикл с условием — while(FileCount < InFiles.Num())
610     Объявляет — TArray<FString> FilesInBatch;
611     Цикл — for(int32 FileIndex = 0; FileCount < InFiles.Num() && FileIndex < GitSourceControlConstants::MaxFilesPerBatch; FileIndex++, FileCount++)
613       Вызывает FilesInBatch.Add(InFiles[FileCount])
616     Объявляет — TArray<FString> BatchResults;
617     Объявляет — TArray<FString> BatchErrors;
618     Обновляет bResult операцией &= с RunCommandInternal(TEXT("commit"), InPathToGitBinary, InRepositoryRoot, Parameters, FilesInBatch, BatchResults, BatchErrors)
619     Обновляет OutResults операцией += с BatchResults
620     Обновляет OutErrorMessages операцией += с BatchErrors
623 Иначе
625   Записывает в bResult значение RunCommandInternal(TEXT("commit"), InPathToGitBinary, InRepositoryRoot, InParameters, InFiles, OutResults, OutErrorMessages)
628 Возвращает bResult
```

<a id="sym-151098"></a>

## GitSourceControlUtils::FilenameFromGitStatus

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 645 · function

```
FString GitSourceControlUtils::FilenameFromGitStatus(const FString & InResult)
```

AST · строки 645–658

```
647 Объявляет — int32 RenameIndex;
648 Если (InResult.FindLastChar('>', RenameIndex))
651   Возвращает InResult.RightChop(RenameIndex + 2)
653 Иначе
656   Возвращает InResult.RightChop(3)
```

<a id="sym-151099"></a>

## GitSourceControlUtils::FGitStatusFileMatcher::FGitStatusFileMatcher

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 664 · function

```
GitSourceControlUtils::FGitStatusFileMatcher::FGitStatusFileMatcher(const FString & InAbsoluteFilename)
```

AST · строки 664–667

```
665 Инициализирует — : AbsoluteFilename(InAbsoluteFilename)
666 Пустое тело функции.
```

<a id="sym-151100"></a>

## GitSourceControlUtils::FGitStatusFileMatcher::operator ()

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 669 · function

```
bool GitSourceControlUtils::FGitStatusFileMatcher::operator ()(const FString & InResult) const
```

AST · строки 669–672

```
671 Возвращает AbsoluteFilename.Contains(FilenameFromGitStatus(InResult))
```

<a id="sym-151101"></a>

## GitSourceControlUtils::FGitStatusParser::FGitStatusParser

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 694 · function

```
GitSourceControlUtils::FGitStatusParser::FGitStatusParser(const FString & InResult)
```

AST · строки 694–743

```
696 Объявляет — TCHAR IndexState = InResult[0];
697 Объявляет — TCHAR WCopyState = InResult[1];
698 Если ( (IndexState == 'U' || WCopyState == 'U') || (IndexState == 'A' && WCopyState == 'A') || (IndexState == 'D' && WCopyState == 'D'))
704   Записывает в State значение EWorkingCopyState::Conflicted
706 Иначе
706   Если (IndexState == 'A')
708     Записывает в State значение EWorkingCopyState::Added
710   Иначе
710     Если (IndexState == 'D')
712       Записывает в State значение EWorkingCopyState::Deleted
714     Иначе
714       Если (WCopyState == 'D')
716         Записывает в State значение EWorkingCopyState::Missing
718       Иначе
718         Если (IndexState == 'M' || WCopyState == 'M')
720           Записывает в State значение EWorkingCopyState::Modified
722         Иначе
722           Если (IndexState == 'R')
724             Записывает в State значение EWorkingCopyState::Renamed
726           Иначе
726             Если (IndexState == 'C')
728               Записывает в State значение EWorkingCopyState::Copied
730             Иначе
730               Если (IndexState == '?' || WCopyState == '?')
732                 Записывает в State значение EWorkingCopyState::NotControlled
734               Иначе
734                 Если (IndexState == '!' || WCopyState == '!')
736                   Записывает в State значение EWorkingCopyState::Ignored
738                 Иначе
741                   Записывает в State значение EWorkingCopyState::Unknown
```

<a id="sym-151102"></a>

## GitSourceControlUtils::FGitConflictStatusParser::FGitConflictStatusParser

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 764 · function

```
GitSourceControlUtils::FGitConflictStatusParser::FGitConflictStatusParser(const TArray<FString> & InResults)
```

AST · строки 764–776

```
766 Объявляет — const FString& CommonAncestor = InResults[0];
767 Записывает в CommonAncestorFileId значение CommonAncestor.Mid(7, 40)
768 Записывает в CommonAncestorFilename значение CommonAncestor.Right(50)
770 Если (ensure(InResults.IsValidIndex(2)))
772   Объявляет — const FString& RemoteBranch = InResults[2];
773   Записывает в RemoteFileId значение RemoteBranch.Mid(7, 40)
774   Записывает в RemoteFilename значение RemoteBranch.Right(50)
```

<a id="sym-151103"></a>

## GitSourceControlUtils::RunGetConflictStatus

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 786 · function

```
void GitSourceControlUtils::RunGetConflictStatus(const FString & InPathToGitBinary,const FString & InRepositoryRoot,const FString & InFile,FGitSourceControlState & InOutFileState)
```

AST · строки 786–804

```
788 Объявляет — TArray<FString> ErrorMessages;
789 Объявляет — TArray<FString> Results;
790 Объявляет — TArray<FString> Files;
791 Вызывает Files.Add(InFile)
792 Объявляет — TArray<FString> Parameters;
793 Вызывает Parameters.Add(TEXT("--unmerged"))
794 Объявляет — bool bResult = RunCommandInternal(TEXT("ls-files"), InPathToGitBinary, InRepositoryRoot, Parameters, Files, Results, ErrorMessages);
795 Если (bResult && Results.Num() == 3)
798   Объявляет — FGitConflictStatusParser ConflictStatus(Results);
799   Записывает в InOutFileState.PendingResolveInfo.BaseFile значение ConflictStatus.CommonAncestorFilename
800   Записывает в InOutFileState.PendingResolveInfo.BaseRevision значение ConflictStatus.CommonAncestorFileId
801   Записывает в InOutFileState.PendingResolveInfo.RemoteFile значение ConflictStatus.RemoteFilename
802   Записывает в InOutFileState.PendingResolveInfo.RemoteRevision значение ConflictStatus.RemoteFileId
```

<a id="sym-151104"></a>

## GitSourceControlUtils::AbsoluteFilenames

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 807 · function

```
void GitSourceControlUtils::AbsoluteFilenames(const FString & InRepositoryRoot,TArray<FString> & InFileNames)
```

AST · строки 807–813

```
809 Перебор — for(auto& FileName : InFileNames)
811   Записывает в FileName значение FPaths::ConvertRelativePathToFull(InRepositoryRoot, FileName)
```

<a id="sym-151105"></a>

## GitSourceControlUtils::ListFilesInDirectoryRecurse

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 819 · function

```
bool GitSourceControlUtils::ListFilesInDirectoryRecurse(const FString & InPathToGitBinary,const FString & InRepositoryRoot,const FString & InDirectory,TArray<FString> & OutFiles)
```

AST · строки 819–827

```
821 Объявляет — TArray<FString> ErrorMessages;
822 Объявляет — TArray<FString> Directory;
823 Вызывает Directory.Add(InDirectory)
824 Объявляет — const bool bResult = RunCommandInternal(TEXT("ls-files"), InPathToGitBinary, InRepositoryRoot, TArray<FString>(), Directory, OutFiles, ErrorMessages);
825 Вызывает AbsoluteFilenames(InRepositoryRoot, OutFiles)
826 Возвращает bResult
```

<a id="sym-151106"></a>

## GitSourceControlUtils::ParseFileStatusResult

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 839 · function

```
void GitSourceControlUtils::ParseFileStatusResult(const FString & InPathToGitBinary,const FString & InRepositoryRoot,const TArray<FString> & InFiles,const TArray<FString> & InResults,TArray<FGitSourceControlState> & OutStates)
```

AST · строки 839–877

```
841 Объявляет — const FDateTime Now = FDateTime::Now();
844 Перебор — for(const auto& File : InFiles)
846   Объявляет — FGitSourceControlState FileState(File);
848   Объявляет — int32 IdxResult = InResults.IndexOfByPredicate(FGitStatusFileMatcher(File));
849   Если (IdxResult != INDEX_NONE)
852     Объявляет — FGitStatusParser StatusParser(InResults[IdxResult]);
853     Записывает в FileState.WorkingCopyState значение StatusParser.State
854     Если (FileState.IsConflicted())
857       Вызывает RunGetConflictStatus(InPathToGitBinary, InRepositoryRoot, File, FileState)
860   Иначе
863     Если (FPaths::FileExists(File))
866       Записывает в FileState.WorkingCopyState значение EWorkingCopyState::Unchanged
868     Иначе
871       Записывает в FileState.WorkingCopyState значение EWorkingCopyState::NotControlled
874   Записывает в FileState.TimeStamp значение Now
875   Вызывает OutStates.Add(FileState)
```

<a id="sym-151107"></a>

## GitSourceControlUtils::ParseDirectoryStatusResult

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 886 · function

```
void GitSourceControlUtils::ParseDirectoryStatusResult(const FString & InPathToGitBinary,const FString & InRepositoryRoot,const TArray<FString> & InResults,TArray<FGitSourceControlState> & OutStates)
```

AST · строки 886–903

```
889 Перебор — for(const FString& Result : InResults)
891   Объявляет — const FString RelativeFilename = FilenameFromGitStatus(Result);
892   Объявляет — const FString File = FPaths::ConvertRelativePathToFull(InRepositoryRoot, RelativeFilename);
894   Объявляет — FGitSourceControlState FileState(File);
895   Объявляет — FGitStatusParser StatusParser(Result);
896   Если ((EWorkingCopyState::Deleted == StatusParser.State) || (EWorkingCopyState::Missing == StatusParser.State) || (EWorkingCopyState::NotControlled == StatusParser.State))
898     Записывает в FileState.WorkingCopyState значение StatusParser.State
899     Вызывает FileState.TimeStamp.Now()
900     Вызывает OutStates.Add(MoveTemp(FileState))
```

<a id="sym-151108"></a>

## GitSourceControlUtils::ParseStatusResults

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 917 · function

```
void GitSourceControlUtils::ParseStatusResults(const FString & InPathToGitBinary,const FString & InRepositoryRoot,const TArray<FString> & InFiles,const TArray<FString> & InResults,TArray<FGitSourceControlState> & OutStates)
```

AST · строки 917–939

```
919 Если (1 == InFiles.Num() && FPaths::DirectoryExists(InFiles[0]))
923   Объявляет — TArray<FString> Files;
924   Объявляет — const FString& Directory = InFiles[0];
925   Объявляет — const bool bResult = ListFilesInDirectoryRecurse(InPathToGitBinary, InRepositoryRoot, Directory, Files);
926   Если (bResult)
928     Вызывает ParseFileStatusResult(InPathToGitBinary, InRepositoryRoot, Files, InResults, OutStates)
932   Вызывает ParseDirectoryStatusResult(InPathToGitBinary, InRepositoryRoot, InResults, OutStates)
934 Иначе
937   Вызывает ParseFileStatusResult(InPathToGitBinary, InRepositoryRoot, InFiles, InResults, OutStates)
```

<a id="sym-151109"></a>

## GitSourceControlUtils::RunUpdateStatus

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 942 · function

```
bool GitSourceControlUtils::RunUpdateStatus(const FString & InPathToGitBinary,const FString & InRepositoryRoot,const TArray<FString> & InFiles,TArray<FString> & OutErrorMessages,TArray<FGitSourceControlState> & OutStates)
```

AST · строки 942–995

```
944 Объявляет — bool bResults = true;
945 Объявляет — TArray<FString> Results;
946 Объявляет — TArray<FString> Parameters;
947 Вызывает Parameters.Add(TEXT("--porcelain"))
948 Вызывает Parameters.Add(TEXT("--ignored"))
952 Объявляет — TMap<FString, TArray<FString>> GroupOfFiles;
953 Перебор — for(const auto& File : InFiles)
955   Объявляет — const FString Path = FPaths::GetPath(*File);
956   Объявляет — TArray<FString>* Group = GroupOfFiles.Find(Path);
957   Если (Group != nullptr)
959     Вызывает Group->Add(File)
961   Иначе
963     Объявляет — TArray<FString> NewGroup;
964     Вызывает NewGroup.Add(File)
965     Вызывает GroupOfFiles.Add(Path, NewGroup)
970 Перебор — for(const auto& Files : GroupOfFiles)
973   Объявляет — const FString Path = FPaths::GetPath(*Files.Value[0]);
974   Объявляет — TArray<FString> OnePath;
977   Если ((1 == Files.Value.Num()) && (FPaths::FileExists(Files.Value[0])))
979     Вызывает OnePath.Add(Files.Value[0])
981   Иначе
983     Вызывает OnePath.Add(Path)
985   Объявляет — TArray<FString> ErrorMessages;
986   Объявляет — const bool bResult = RunCommand(TEXT("status"), InPathToGitBinary, InRepositoryRoot, Parameters, OnePath, Results, ErrorMessages);
987   Вызывает OutErrorMessages.Append(ErrorMessages)
988   Если (bResult)
990     Вызывает ParseStatusResults(InPathToGitBinary, InRepositoryRoot, Files.Value, Results, OutStates)
994 Возвращает bResults
```

<a id="sym-151110"></a>

## GitSourceControlUtils::RunDumpToFile

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 998 · function

```
bool GitSourceControlUtils::RunDumpToFile(const FString & InPathToGitBinary,const FString & InRepositoryRoot,const FString & InParameter,const FString & InDumpFileName)
```

AST · строки 998–1087

```
1000 Объявляет — int32 ReturnCode = -1;
1001 Объявляет — FString FullCommand;
1003 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>("GitSourceControl");
1004 Объявляет — const FGitVersion& GitVersion = GitSourceControl.GetProvider().GetGitVersion();
1006 Если (!InRepositoryRoot.IsEmpty())
1009   Записывает в FullCommand значение TEXT("-C \"")
1010   Обновляет FullCommand операцией += с InRepositoryRoot
1011   Обновляет FullCommand операцией += с TEXT("\" ")
1015 Если (GitVersion.bHasCatFileWithFilters)
1018   Обновляет FullCommand операцией += с TEXT("cat-file --filters ")
1020 Иначе
1023   Обновляет FullCommand операцией += с TEXT("show ")
1027 Обновляет FullCommand операцией += с InParameter
1029 Объявляет — const bool bLaunchDetached = false;
1030 Объявляет — const bool bLaunchHidden = true;
1031 Объявляет — const bool bLaunchReallyHidden = bLaunchHidden;
1033 Объявляет — void* PipeRead = nullptr;
1034 Объявляет — void* PipeWrite = nullptr;
1036 Вызывает verify(FPlatformProcess::CreatePipe(PipeRead, PipeWrite))
1038 Объявляет — FProcHandle ProcessHandle = FPlatformProcess::CreateProc(*InPathToGitBinary, *FullCommand, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, nullptr, 0, *InRepositoryRoot, PipeWrite, nullptr, nullptr);
1039 Если (ProcessHandle.IsValid())
1041   Вызывает FPlatformProcess::Sleep(0.01f)
1043   Объявляет — TArray<uint8> BinaryFileContent;
1044   Цикл с условием — while(FPlatformProcess::IsProcRunning(ProcessHandle))
1046     Объявляет — TArray<uint8> BinaryData;
1047     Если (FPlatformProcess::ReadPipeToArray(PipeRead, BinaryData))
1049       Вызывает BinaryFileContent.Append(MoveTemp(BinaryData))
1052   Объявляет — TArray<uint8> BinaryData;
1053   Цикл с условием — while(FPlatformProcess::ReadPipeToArray(PipeRead, BinaryData))
1055     Вызывает BinaryFileContent.Append(MoveTemp(BinaryData))
1058   Вызывает FPlatformProcess::GetProcReturnCode(ProcessHandle, &ReturnCode)
1059   Если (ReturnCode == 0)
1062     Если (FFileHelper::SaveArrayToFile(BinaryFileContent, *InDumpFileName))
1064       Вызывает UE_LOGF(LogSourceControl, Log, "Writed '%ls' (%do)", *InDumpFileName, BinaryFileContent.Num())
1066     Иначе
1068       Вызывает UE_LOGF(LogSourceControl, Error, "Could not write %ls", *InDumpFileName)
1069       Записывает в ReturnCode значение -1
1072   Иначе
1074     Вызывает UE_LOGF(LogSourceControl, Error, "DumpToFile: ReturnCode=%d", ReturnCode)
1077   Вызывает FPlatformProcess::CloseProc(ProcessHandle)
1079 Иначе
1081   Вызывает UE_LOGF(LogSourceControl, Error, "Failed to launch 'git cat-file'")
1084 Вызывает FPlatformProcess::ClosePipe(PipeRead, PipeWrite)
1086 Возвращает (ReturnCode == 0)
```

<a id="sym-151111"></a>

## GitSourceControlUtils::LogStatusToString

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 1106 · function

```
FString GitSourceControlUtils::LogStatusToString(TCHAR InStatus)
```

AST · строки 1106–1133

```
1108 Выбор ветви — switch(InStatus)
1110   Ветка TEXT(' ')
1111     Возвращает FString("unmodified")
1112   Ветка TEXT('M')
1113     Возвращает FString("modified")
1114   Ветка TEXT('A')
1115     Возвращает FString("add")
1116   Ветка TEXT('D')
1117     Возвращает FString("delete")
1118   Ветка TEXT('R')
1119     Возвращает FString("branch")
1120   Ветка TEXT('C')
1121     Возвращает FString("branch")
1122   Ветка TEXT('T')
1123     Возвращает FString("type changed")
1124   Ветка TEXT('U')
1125     Возвращает FString("unmerged")
1126   Ветка TEXT('X')
1127     Возвращает FString("unknown")
1128   Ветка TEXT('B')
1129     Возвращает FString("broked pairing")
1132 Возвращает FString()
```

<a id="sym-151112"></a>

## GitSourceControlUtils::ParseLogResults

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 1161 · function

```
void GitSourceControlUtils::ParseLogResults(const TArray<FString> & InResults,TGitSourceControlHistory & OutHistory)
```

AST · строки 1161–1231

```
1163 Объявляет — TSharedRef<FGitSourceControlRevision, ESPMode::ThreadSafe> SourceControlRevision = MakeShareable(new FGitSourceControlRevision);
1164 Перебор — for(const auto& Result : InResults)
1166   Если (Result.StartsWith(TEXT("commit ")))
1169     Если (SourceControlRevision->RevisionNumber != 0)
1171       Вызывает OutHistory.Add(MoveTemp(SourceControlRevision))
1173       Записывает в SourceControlRevision значение MakeShareable(new FGitSourceControlRevision)
1175     Записывает в SourceControlRevision->CommitId значение Result.RightChop(7)
1176     Записывает в SourceControlRevision->ShortCommitId значение SourceControlRevision->CommitId.Left(8)
1177     Записывает в SourceControlRevision->CommitIdNumber значение FParse::HexNumber(*SourceControlRevision->ShortCommitId)
1178     Записывает в SourceControlRevision->RevisionNumber значение -1
1180   Иначе
1180     Если (Result.StartsWith(TEXT("Author: ")))
1183       Объявляет — FString UserNameEmail = Result.RightChop(8);
1184       Объявляет — int32 EmailIndex = 0;
1185       Если (UserNameEmail.FindLastChar('<', EmailIndex))
1187         Записывает в SourceControlRevision->UserName значение UserNameEmail.Left(EmailIndex - 1)
1190     Иначе
1190       Если (Result.StartsWith(TEXT("Date:   ")))
1192         Объявляет — FString Date = Result.RightChop(8);
1193         Записывает в SourceControlRevision->Date значение FDateTime::FromUnixTimestamp(FCString::Atoi(*Date))
1196       Иначе
1196         Если (Result.StartsWith(TEXT("    ")))
1198           Обновляет SourceControlRevision->Description операцией += с Result.RightChop(4)
1199           Обновляет SourceControlRevision->Description операцией += с TEXT("\n")
1201         Иначе
1203           Объявляет — const TCHAR Status = Result[0];
1204           Записывает в SourceControlRevision->Action значение LogStatusToString(Status)
1206           Объявляет — int32 IdxTab;
1207           Если (Result.FindLastChar('\t', IdxTab))
1209             Записывает в SourceControlRevision->Filename значение Result.RightChop(IdxTab + 1)
1214 Если (SourceControlRevision->RevisionNumber != 0)
1216   Вызывает OutHistory.Add(MoveTemp(SourceControlRevision))
1220 Цикл — for(int32 RevisionIndex = 0; RevisionIndex < OutHistory.Num(); RevisionIndex++)
1222   Объявляет — const auto& SourceControlRevisionItem = OutHistory[RevisionIndex];
1223   Записывает в SourceControlRevisionItem->RevisionNumber значение OutHistory.Num() - RevisionIndex
1226   Если ((SourceControlRevisionItem->Action == "branch") && (RevisionIndex < OutHistory.Num() - 1))
1228     Записывает в SourceControlRevisionItem->BranchSource значение OutHistory[RevisionIndex + 1]
```

<a id="sym-151113"></a>

## GitSourceControlUtils::FGitLsTreeParser::FGitLsTreeParser

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 1243 · function

```
GitSourceControlUtils::FGitLsTreeParser::FGitLsTreeParser(const TArray<FString> & InResults)
```

AST · строки 1243–1253

```
1245 Объявляет — const FString& FirstResult = InResults[0];
1246 Записывает в FileHash значение FirstResult.Mid(12, 40)
1247 Объявляет — int32 IdxTab;
1248 Если (FirstResult.FindChar('\t', IdxTab))
1250   Объявляет — const FString SizeString = FirstResult.Mid(53, IdxTab - 53);
1251   Записывает в FileSize значение FCString::Atoi(*SizeString)
```

<a id="sym-151114"></a>

## GitSourceControlUtils::RunGetHistory

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 1260 · function

```
bool GitSourceControlUtils::RunGetHistory(const FString & InPathToGitBinary,const FString & InRepositoryRoot,const FString & InFile,bool bMergeConflict,TArray<FString> & OutErrorMessages,TGitSourceControlHistory & OutHistory)
```

AST · строки 1260–1304

```
1262 Объявляет — bool bResults;
1264 Объявляет — TArray<FString> Results;
1265 Объявляет — TArray<FString> Parameters;
1266 Вызывает Parameters.Add(TEXT("--follow"))
1267 Вызывает Parameters.Add(TEXT("--date=raw"))
1268 Вызывает Parameters.Add(TEXT("--name-status"))
1269 Вызывает Parameters.Add(TEXT("--pretty=medium"))
1270 Если (bMergeConflict)
1274   Вызывает Parameters.Add(TEXT("MERGE_HEAD"))
1275   Вызывает Parameters.Add(TEXT("--max-count 1"))
1277 Объявляет — TArray<FString> Files;
1278 Вызывает Files.Add(*InFile)
1279 Записывает в bResults значение RunCommand(TEXT("log"), InPathToGitBinary, InRepositoryRoot, Parameters, Files, Results, OutErrorMessages)
1280 Если (bResults)
1282   Вызывает ParseLogResults(Results, OutHistory)
1285 Перебор — for(auto& Revision : OutHistory)
1288   Объявляет — TArray<FString> Results;
1289   Объявляет — TArray<FString> Parameters;
1290   Вызывает Parameters.Add(TEXT("--long"))
1291   Вызывает Parameters.Add(Revision->GetRevision())
1292   Объявляет — TArray<FString> Files;
1293   Вызывает Files.Add(*Revision->GetFilename())
1294   Обновляет bResults операцией &= с RunCommand(TEXT("ls-tree"), InPathToGitBinary, InRepositoryRoot, Parameters, Files, Results, OutErrorMessages)
1295   Если (bResults && Results.Num())
1297     Объявляет — FGitLsTreeParser LsTree(Results);
1298     Записывает в Revision->FileHash значение LsTree.FileHash
1299     Записывает в Revision->FileSize значение LsTree.FileSize
1303 Возвращает bResults
```

<a id="sym-151115"></a>

## GitSourceControlUtils::UpdateCachedStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 1306 · function

```
bool GitSourceControlUtils::UpdateCachedStates(const TArray<FGitSourceControlState> & InStates)
```

AST · строки 1306–1325

```
1308 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>( "GitSourceControl" );
1309 Объявляет — FGitSourceControlProvider& Provider = GitSourceControl.GetProvider();
1310 Объявляет — int NbStatesUpdated = 0;
1312 Перебор — for(const auto& InState : InStates)
1314   Объявляет — TSharedRef<FGitSourceControlState, ESPMode::ThreadSafe> State = Provider.GetStateInternal(InState.LocalFilename);
1315   Если (State->WorkingCopyState != InState.WorkingCopyState)
1317     Записывает в State->WorkingCopyState значение InState.WorkingCopyState
1318     Записывает в State->PendingResolveInfo значение InState.PendingResolveInfo
1320     Операция — NbStatesUpdated++
1324 Возвращает (NbStatesUpdated > 0)
```

<a id="sym-151116"></a>

## GitSourceControlUtils::FRemoveRedundantErrors::FRemoveRedundantErrors

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 1332 · function

```
GitSourceControlUtils::FRemoveRedundantErrors::FRemoveRedundantErrors(const FString & InFilter)
```

AST · строки 1332–1335

```
1333 Инициализирует — : Filter(InFilter)
1334 Пустое тело функции.
```

<a id="sym-151117"></a>

## GitSourceControlUtils::FRemoveRedundantErrors::operator ()

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 1337 · function

```
bool GitSourceControlUtils::FRemoveRedundantErrors::operator ()(const FString & String) const
```

AST · строки 1337–1345

```
1339 Если (String.Contains(Filter))
1341   Возвращает true
1344 Возвращает false
```

<a id="sym-151118"></a>

## GitSourceControlUtils::RemoveRedundantErrors

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.cpp, строка 1351 · function

```
void GitSourceControlUtils::RemoveRedundantErrors(FGitSourceControlCommand & InCommand,const FString & InFilter)
```

AST · строки 1351–1370

```
1353 Объявляет — bool bFoundRedundantError = false;
1354 Цикл — for(auto Iter(InCommand.ErrorMessages.CreateConstIterator()); Iter; Iter++)
1356   Если (Iter->Contains(InFilter))
1358     Вызывает InCommand.InfoMessages.Add(*Iter)
1359     Записывает в bFoundRedundantError значение true
1363 Вызывает InCommand.ErrorMessages.RemoveAll( FRemoveRedundantErrors(InFilter) )
1366 Если (bFoundRedundantError && InCommand.ErrorMessages.Num() == 0 && !InCommand.bCommandSuccessful)
1368   Записывает в InCommand.bCommandSuccessful значение true
```

<a id="sym-151119"></a>

## FGitScopedTempFile::FGitScopedTempFile

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 19 · prototype

```
FGitScopedTempFile::FGitScopedTempFile(const FText & InText)
```

[Разбор связанной реализации](symbols-0152.md#sym-151080)

Комментарий исходника

```
Constructor - open & write string to temp file
```

<a id="sym-151120"></a>

## FGitScopedTempFile::~FGitScopedTempFile

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 22 · prototype

```
FGitScopedTempFile::~FGitScopedTempFile()
```

[Разбор связанной реализации](symbols-0152.md#sym-151081)

Комментарий исходника

```
Destructor - delete temp file
```

<a id="sym-151121"></a>

## FGitScopedTempFile::GetFilename

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 25 · prototype

```
const FString & FGitScopedTempFile::GetFilename() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151082)

Комментарий исходника

```
Get the filename of this temp file - empty if it failed to be created
```

<a id="sym-151122"></a>

## GitSourceControlUtils::FindGitBinaryPath

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 41 · prototype

```
FString GitSourceControlUtils::FindGitBinaryPath()
```

[Разбор связанной реализации](symbols-0152.md#sym-151085)

Комментарий исходника

```
Find the path to the Git binary, looking into a few places (standalone Git install, and other common tools embedding Git)
@returns the path to the Git binary if found, or an empty string.
```

<a id="sym-151123"></a>

## GitSourceControlUtils::CheckGitAvailability

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 49 · prototype

```
bool GitSourceControlUtils::CheckGitAvailability(const FString & InPathToGitBinary,FGitVersion * OutVersion=nullptr)
```

[Разбор связанной реализации](symbols-0152.md#sym-151086)

Комментарий исходника

```
Run a Git "version" command to check the availability of the binary.
@param InPathToGitBinary		The path to the Git binary
@param OutGitVersion         If provided, populate with the git version parsed from "version" command
@returns true if the command succeeded and returned no errors
```

<a id="sym-151124"></a>

## GitSourceControlUtils::ParseGitVersion

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 56 · prototype

```
void GitSourceControlUtils::ParseGitVersion(const FString & InVersionString,FGitVersion * OutVersion)
```

[Разбор связанной реализации](symbols-0152.md#sym-151087)

Комментарий исходника

```
Parse the output from the "version" command into GitMajorVersion and GitMinorVersion.
@param InVersionString       The version string returned by `git --version`
@param OutVersion            The FGitVersion to populate
```

<a id="sym-151125"></a>

## GitSourceControlUtils::FindGitCapabilities

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 63 · prototype

```
void GitSourceControlUtils::FindGitCapabilities(const FString & InPathToGitBinary,FGitVersion * OutVersion)
```

[Разбор связанной реализации](symbols-0152.md#sym-151089)

Комментарий исходника

```
Check git for various optional capabilities by various means.
@param InPathToGitBinary		The path to the Git binary
@param OutGitVersion			If provided, populate with the git version parsed from "version" command
```

<a id="sym-151126"></a>

## GitSourceControlUtils::FindGitLfsCapabilities

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 70 · prototype

```
void GitSourceControlUtils::FindGitLfsCapabilities(const FString & InPathToGitBinary,FGitVersion * OutVersion)
```

[Разбор связанной реализации](symbols-0152.md#sym-151090)

Комментарий исходника

```
Run a Git "lfs" command to check the availability of the "Large File System" extension.
@param InPathToGitBinary		The path to the Git binary
@param OutGitVersion			If provided, populate with the git version parsed from "version" command
```

<a id="sym-151127"></a>

## GitSourceControlUtils::FindRootDirectory

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 78 · prototype

```
bool GitSourceControlUtils::FindRootDirectory(const FString & InPath,FString & OutRepositoryRoot)
```

[Разбор связанной реализации](symbols-0152.md#sym-151091)

Комментарий исходника

```
Find the root of the Git repository, looking from the provided path and upward in its parent directories
@param InPath				The path to the Game Directory (or any path or file in any git repository)
@param OutRepositoryRoot		The path to the root directory of the Git repository if found, else the path to the ProjectDir
@returns true if the command succeeded and returned no errors
```

<a id="sym-151128"></a>

## GitSourceControlUtils::GetUserConfig

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 87 · prototype

```
void GitSourceControlUtils::GetUserConfig(const FString & InPathToGitBinary,const FString & InRepositoryRoot,FString & OutUserName,FString & OutUserEmail)
```

[Разбор связанной реализации](symbols-0152.md#sym-151093)

Комментарий исходника

```
Get Git config user.name & user.email
@param	InPathToGitBinary	The path to the Git binary
@param	InRepositoryRoot	The Git repository from where to run the command - usually the Game directory (can be empty)
@param	OutUserName			Name of the Git user configured for this repository (or globaly)
@param	OutEmailName		E-mail of the Git user configured for this repository (or globaly)
```

<a id="sym-151129"></a>

## GitSourceControlUtils::GetBranchName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 96 · prototype

```
bool GitSourceControlUtils::GetBranchName(const FString & InPathToGitBinary,const FString & InRepositoryRoot,FString & OutBranchName)
```

[Разбор связанной реализации](symbols-0152.md#sym-151094)

Комментарий исходника

```
Get Git current checked-out branch
@param	InPathToGitBinary	The path to the Git binary
@param	InRepositoryRoot	The Git repository from where to run the command - usually the Game directory
@param	OutBranchName		Name of the current checked-out branch (if any, ie. not in detached HEAD)
@returns true if the command succeeded and returned no errors
```

<a id="sym-151130"></a>

## GitSourceControlUtils::GetRemoteUrl

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 105 · prototype

```
bool GitSourceControlUtils::GetRemoteUrl(const FString & InPathToGitBinary,const FString & InRepositoryRoot,FString & OutRemoteUrl)
```

[Разбор связанной реализации](symbols-0152.md#sym-151095)

Комментарий исходника

```
Get the URL of the "origin" defaut remote server
@param	InPathToGitBinary	The path to the Git binary
@param	InRepositoryRoot	The Git repository from where to run the command - usually the Game directory
@param	OutRemoteUrl		URL of "origin" defaut remote server
@returns true if the command succeeded and returned no errors
```

<a id="sym-151131"></a>

## GitSourceControlUtils::RunCommand

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 119 · prototype

```
bool GitSourceControlUtils::RunCommand(const FString & InCommand,const FString & InPathToGitBinary,const FString & InRepositoryRoot,const TArray<FString> & InParameters,const TArray<FString> & InFiles,TArray<FString> & OutResults,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0152.md#sym-151096)

Комментарий исходника

```
Run a Git command - output is a string TArray.

@param	InCommand			The Git command - e.g. commit
@param	InPathToGitBinary	The path to the Git binary
@param	InRepositoryRoot	The Git repository from where to run the command - usually the Game directory (can be empty)
@param	InParameters		The parameters to the Git command
@param	InFiles				The files to be operated on
@param	OutResults			The results (from StdOut) as an array per-line
@param	OutErrorMessages	Any errors (from StdErr) as an array per-line
@returns true if the command succeeded and returned no errors
```

<a id="sym-151132"></a>

## GitSourceControlUtils::RunCommit

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 131 · prototype

```
bool GitSourceControlUtils::RunCommit(const FString & InPathToGitBinary,const FString & InRepositoryRoot,const TArray<FString> & InParameters,const TArray<FString> & InFiles,TArray<FString> & OutResults,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0152.md#sym-151097)

Комментарий исходника

```
Run a Git "commit" command by batches.

@param	InPathToGitBinary	The path to the Git binary
@param	InRepositoryRoot	The Git repository from where to run the command - usually the Game directory
@param	InParameter			The parameters to the Git commit command
@param	InFiles				The files to be operated on
@param	OutErrorMessages	Any errors (from StdErr) as an array per-line
@returns true if the command succeeded and returned no errors
```

<a id="sym-151133"></a>

## GitSourceControlUtils::RunUpdateStatus

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 142 · prototype

```
bool GitSourceControlUtils::RunUpdateStatus(const FString & InPathToGitBinary,const FString & InRepositoryRoot,const TArray<FString> & InFiles,TArray<FString> & OutErrorMessages,TArray<FGitSourceControlState> & OutStates)
```

[Разбор связанной реализации](symbols-0152.md#sym-151109)

Комментарий исходника

```
Run a Git "status" command and parse it.

@param	InPathToGitBinary	The path to the Git binary
@param	InRepositoryRoot	The Git repository from where to run the command - usually the Game directory (can be empty)
@param	InFiles				The files to be operated on
@param	OutErrorMessages	Any errors (from StdErr) as an array per-line
@returns true if the command succeeded and returned no errors
```

<a id="sym-151134"></a>

## GitSourceControlUtils::RunDumpToFile

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 153 · prototype

```
bool GitSourceControlUtils::RunDumpToFile(const FString & InPathToGitBinary,const FString & InRepositoryRoot,const FString & InParameter,const FString & InDumpFileName)
```

[Разбор связанной реализации](symbols-0152.md#sym-151110)

Комментарий исходника

```
Run a Git "cat-file" command to dump the binary content of a revision into a file.

@param	InPathToGitBinary	The path to the Git binary
@param	InRepositoryRoot	The Git repository from where to run the command - usually the Game directory
@param	InParameter			The parameters to the Git show command (rev:path)
@param	InDumpFileName		The temporary file to dump the revision
@returns true if the command succeeded and returned no errors
```

<a id="sym-151135"></a>

## GitSourceControlUtils::RunGetHistory

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 165 · prototype

```
bool GitSourceControlUtils::RunGetHistory(const FString & InPathToGitBinary,const FString & InRepositoryRoot,const FString & InFile,bool bMergeConflict,TArray<FString> & OutErrorMessages,TGitSourceControlHistory & OutHistory)
```

[Разбор связанной реализации](symbols-0152.md#sym-151114)

Комментарий исходника

```
Run a Git "log" command and parse it.

@param	InPathToGitBinary	The path to the Git binary
@param	InRepositoryRoot	The Git repository from where to run the command - usually the Game directory
@param	InFile				The file to be operated on
@param	bMergeConflict		In case of a merge conflict, we also need to get the tip of the "remote branch" (MERGE_HEAD) before the log of the "current branch" (HEAD)
@param	OutErrorMessages	Any errors (from StdErr) as an array per-line
@param	OutHistory			The history of the file
```

<a id="sym-151136"></a>

## GitSourceControlUtils::UpdateCachedStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 171 · prototype

```
bool GitSourceControlUtils::UpdateCachedStates(const TArray<FGitSourceControlState> & InStates)
```

[Разбор связанной реализации](symbols-0152.md#sym-151115)

Комментарий исходника

```
Helper function for various commands to update cached states.
@returns true if any states were updated
```

<a id="sym-151137"></a>

## GitSourceControlUtils::RemoveRedundantErrors

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/GitSourceControlUtils.h, строка 177 · prototype

```
void GitSourceControlUtils::RemoveRedundantErrors(FGitSourceControlCommand & InCommand,const FString & InFilter)
```

[Разбор связанной реализации](symbols-0152.md#sym-151118)

Комментарий исходника

```
Remove redundant errors (that contain a particular string) and also
update the commands success status if all errors were removed.
```

<a id="sym-151138"></a>

## IGitSourceControlWorker::GetName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/IGitSourceControlWorker.h, строка 13 · prototype

```
FName IGitSourceControlWorker::GetName() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-151139"></a>

## IGitSourceControlWorker::Execute

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/IGitSourceControlWorker.h, строка 18 · prototype

```
bool IGitSourceControlWorker::Execute(class FGitSourceControlCommand & InCommand)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-151140"></a>

## IGitSourceControlWorker::UpdateStates

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/IGitSourceControlWorker.h, строка 24 · prototype

```
bool IGitSourceControlWorker::UpdateStates() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-151141"></a>

## SGitSourceControlSettings::Construct

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 24 · function

```
void SGitSourceControlSettings::Construct(const FArguments & InArgs)
```

AST · строки 24–311

```
26 Записывает в bAutoCreateGitIgnore значение true
27 Записывает в bAutoCreateReadme значение true
28 Записывает в bAutoCreateGitAttributes значение false
29 Записывает в bAutoInitialCommit значение true
31 Записывает в InitialCommitMessage значение LOCTEXT("InitialCommitMessage", "Initial commit")
33 Объявляет — const FText FileFilterType = NSLOCTEXT("GitSourceControl", "Executables", "Executables");
34 Ветка препроцессора — #if PLATFORM_WINDOWS
35   Объявляет — const FString FileFilterText = FString::Printf(TEXT("%s (*.exe)|*.exe"), *FileFilterType.ToString());
36   Ветка препроцессора — #else
37     Объявляет — const FString FileFilterText = FString::Printf(TEXT("%s"), *FileFilterType.ToString());
40 Записывает в ReadmeContent значение FText::FromString(FString(TEXT("# ")) + FApp::GetProjectName() + "\n\nDeveloped with Unreal Engine 5\n")
42 Операция — ChildSlot [ SNew(SVerticalBox) // Path to the Git command line executable +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("BinaryPathLabel", "Git Path")) .ToolTipText(LOCTEXT("BinaryPathLabel_Tooltip", "Path to Git binary")) ] +SHorizontalBox::Slot() .FillWidth(2.0f) [ SNew(SFilePathPicker) .BrowseButtonImage(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .BrowseButtonStyle(FAppStyle::Get(), "HoverHintOnly") .BrowseButtonToolTip(LOCTEXT("BinaryPathLabel_Tooltip", "Path to Git binary")) .BrowseDirectory(FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN)) .BrowseTitle(LOCTEXT("BinaryPathBrowseTitle", "File picker...")) .FilePath(this, &SGitSourceControlSettings::GetBinaryPathString) .FileTypeFilter(FileFilterText) .OnPathPicked(this, &SGitSourceControlSettings::OnBinaryPathPicked) ] ] // Root of the local repository +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("RepositoryRootLabel", "Root of the repository")) .ToolTipText(LOCTEXT("RepositoryRootLabel_Tooltip", "Path to the root of the Git repository")) ] +SHorizontalBox::Slot() .FillWidth(2.0f) [ SNew(STextBlock) .Text(this, &SGitSourceControlSettings::GetPathToRepositoryRoot) .ToolTipText(LOCTEXT("RepositoryRootLabel_Tooltip", "Path to the root of the Git repository")) ] ] // User Name +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("GitUserName", "User Name")) .ToolTipText(LOCTEXT("GitUserName_Tooltip", "User name configured for the Git repository")) ] +SHorizontalBox::Slot() .FillWidth(2.0f) [ SNew(STextBlock) .Text(this, &SGitSourceControlSettings::GetUserName) .ToolTipText(LOCTEXT("GitUserName_Tooltip", "User name configured for the Git repository")) ] ] // User e-mail +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("GitUserEmail", "E-Mail")) .ToolTipText(LOCTEXT("GitUserEmail_Tooltip", "User e-mail configured for the Git repository")) ] +SHorizontalBox::Slot() .FillWidth(2.0f) [ SNew(STextBlock) .Text(this, &SGitSourceControlSettings::GetUserEmail) .ToolTipText(LOCTEXT("GitUserEmail_Tooltip", "User e-mail configured for the Git repository")) ] ] // Separator +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SSeparator) ] // Explanation text +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SGitSourceControlSettings::CanInitializeGitRepository) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("RepositoryNotFound", "Current Project is not contained in a Git Repository. Fill the form below to initialize a new Repository.")) .WrapTextAt(450.0f) .ToolTipText(LOCTEXT("RepositoryNotFound_Tooltip", "No Repository found at the level or above the current Project")) ] ] // Option to configure the URL of the default remote 'origin' +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SGitSourceControlSettings::CanInitializeGitRepository) .ToolTipText(LOCTEXT("ConfigureOrigin_Tooltip", "Configure the URL of the default remote 'origin'")) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("ConfigureOrigin", "URL of the remote server 'origin'")) ] +SHorizontalBox::Slot() .FillWidth(2.0f) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(this, &SGitSourceControlSettings::GetRemoteUrl) .OnTextCommitted(this, &SGitSourceControlSettings::OnRemoteUrlCommited) ] ] // Option to add a proper .gitignore file (true by default) +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SGitSourceControlSettings::CanInitializeGitRepository) +SHorizontalBox::Slot() [ SNew(SCheckBox) .ForegroundColor(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("CreateGitIgnore_Tooltip", "Create and add a standard '.gitignore' file")) .IsChecked(ECheckBoxState::Checked) .OnCheckStateChanged(this, &SGitSourceControlSettings::OnCheckedCreateGitIgnore) [ SNew(STextBlock) .Text(LOCTEXT("CreateGitIgnore", "Add a .gitignore file")) .ToolTipText(LOCTEXT("CreateGitIgnore_Tooltip", "Create and add a standard '.gitignore' file")) ] ] ] // Option to add a README.md file with custom content +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SGitSourceControlSettings::CanInitializeGitRepository) .ToolTipText(LOCTEXT("CreateReadme_Tooltip", "Add a README.md file")) +SHorizontalBox::Slot() [ SNew(SCheckBox) .ForegroundColor(FSlateColor::UseForeground()) .IsChecked(ECheckBoxState::Checked) .OnCheckStateChanged(this, &SGitSourceControlSettings::OnCheckedCreateReadme) [ SNew(STextBlock) .Text(LOCTEXT("CreateReadme", "Add a basic README.md file")) ] ] +SHorizontalBox::Slot() .Padding(2.0f) [ SNew(SMultiLineEditableTextBox) .Text(this, &SGitSourceControlSettings::GetReadmeContent) .OnTextCommitted(this, &SGitSourceControlSettings::OnReadmeContentCommited) .IsEnabled(this, &SGitSourceControlSettings::GetAutoCreateReadme) .SelectAllTextWhenFocused(true) ] ] // Option to add a proper .gitattributes file for Git LFS (false by default) +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SGitSourceControlSettings::CanInitializeGitRepository) +SHorizontalBox::Slot() [ SNew(SCheckBox) .ForegroundColor(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("CreateGitAttributesAll_Tooltip", "Create and add a '.gitattributes' file to enable Git LFS for the whole 'Content/' directory (needs Git LFS extensions to be installed).")) .IsChecked(ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &SGitSourceControlSettings::OnCheckedCreateGitAttributes) .IsEnabled(this, &SGitSourceControlSettings::CanInitializeGitLfs) [ SNew(STextBlock) .Text(LOCTEXT("CreateGitAttributes", "Add a .gitattributes file to enable Git LFS")) ] ] ] // Option to Make the initial Git commit with custom message +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SGitSourceControlSettings::CanInitializeGitRepository) +SHorizontalBox::Slot() [ SNew(SCheckBox) .ForegroundColor(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("InitialGitCommit_Tooltip", "Make the initial Git commit")) .IsChecked(ECheckBoxState::Checked) .OnCheckStateChanged(this, &SGitSourceControlSettings::OnCheckedInitialCommit) [ SNew(STextBlock) .Text(LOCTEXT("InitialGitCommit", "Make the initial Git Commit")) ] ] +SHorizontalBox::Slot() .Padding(2.0f) [ SNew(SMultiLineEditableTextBox) .Text(this, &SGitSourceControlSettings::GetInitialCommitMessage) .ToolTipText(LOCTEXT("InitialCommitMessage_Tooltip", "Message of initial commit")) .OnTextCommitted(this, &SGitSourceControlSettings::OnInitialCommitMessageCommited) ] ] // Button to initialize the project with Git, create .gitignore/.gitattributes files, and make the first commit) +SVerticalBox::Slot() .FillHeight(2.5f) .Padding(4.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SGitSourceControlSettings::CanInitializeGitRepository) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SButton) .Text(LOCTEXT("GitInitRepository", "Initialize project with Git")) .ToolTipText(LOCTEXT("GitInitRepository_Tooltip", "Initialize current project as a new Git repository")) .OnClicked(this, &SGitSourceControlSettings::OnClickedInitializeGitRepository) .HAlign(HAlign_Center) .ContentPadding(6.0f) ] ] ]
```

<a id="sym-151142"></a>

## SGitSourceControlSettings::~SGitSourceControlSettings

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 313 · function

```
SGitSourceControlSettings::~SGitSourceControlSettings()
```

Передаёт управление RemoveInProgressNotification без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает RemoveInProgressNotification()
```

<a id="sym-151143"></a>

## SGitSourceControlSettings::GetBinaryPathString

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 318 · function

```
FString SGitSourceControlSettings::GetBinaryPathString() const
```

AST · строки 318–322

```
320 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>("GitSourceControl");
321 Возвращает GitSourceControl.AccessSettings().GetBinaryPath()
```

<a id="sym-151144"></a>

## SGitSourceControlSettings::OnBinaryPathPicked

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 324 · function

```
void SGitSourceControlSettings::OnBinaryPathPicked(const FString & PickedPath) const
```

AST · строки 324–338

```
326 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>("GitSourceControl");
327 Объявляет — FString PickedFullPath = FPaths::ConvertRelativePathToFull(PickedPath);
328 Объявляет — const bool bChanged = GitSourceControl.AccessSettings().SetBinaryPath(PickedFullPath);
329 Если (bChanged)
332   Вызывает GitSourceControl.GetProvider().CheckGitAvailability()
333   Если (GitSourceControl.GetProvider().IsGitAvailable())
335     Вызывает GitSourceControl.SaveSettings()
```

<a id="sym-151145"></a>

## SGitSourceControlSettings::GetPathToRepositoryRoot

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 340 · function

```
FText SGitSourceControlSettings::GetPathToRepositoryRoot() const
```

AST · строки 340–344

```
342 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>("GitSourceControl");
343 Возвращает FText::FromString(GitSourceControl.GetProvider().GetPathToRepositoryRoot())
```

<a id="sym-151146"></a>

## SGitSourceControlSettings::GetUserName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 346 · function

```
FText SGitSourceControlSettings::GetUserName() const
```

AST · строки 346–350

```
348 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>("GitSourceControl");
349 Возвращает FText::FromString(GitSourceControl.GetProvider().GetUserName())
```

<a id="sym-151147"></a>

## SGitSourceControlSettings::GetUserEmail

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 352 · function

```
FText SGitSourceControlSettings::GetUserEmail() const
```

AST · строки 352–356

```
354 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>("GitSourceControl");
355 Возвращает FText::FromString(GitSourceControl.GetProvider().GetUserEmail())
```

<a id="sym-151148"></a>

## SGitSourceControlSettings::CanInitializeGitRepository

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 358 · function

```
EVisibility SGitSourceControlSettings::CanInitializeGitRepository() const
```

AST · строки 358–364

```
360 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>("GitSourceControl");
361 Объявляет — const bool bGitAvailable = GitSourceControl.GetProvider().IsGitAvailable();
362 Объявляет — const bool bGitRepositoryFound = GitSourceControl.GetProvider().IsEnabled();
363 Возвращает (bGitAvailable && !bGitRepositoryFound) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-151149"></a>

## SGitSourceControlSettings::CanInitializeGitLfs

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 366 · function

```
bool SGitSourceControlSettings::CanInitializeGitLfs() const
```

AST · строки 366–373

```
368 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>("GitSourceControl");
369 Объявляет — const FString& PathToGitBinary = GitSourceControl.AccessSettings().GetBinaryPath();
370 Объявляет — const bool bGitLfsAvailable = GitSourceControl.GetProvider().GetGitVersion().bHasGitLfs;
371 Объявляет — const bool bGitRepositoryFound = GitSourceControl.GetProvider().IsEnabled();
372 Возвращает (bGitLfsAvailable && !bGitRepositoryFound)
```

<a id="sym-151150"></a>

## SGitSourceControlSettings::OnClickedInitializeGitRepository

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 375 · function

```
FReply SGitSourceControlSettings::OnClickedInitializeGitRepository()
```

AST · строки 375–446

```
377 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>("GitSourceControl");
378 Объявляет — const FString& PathToGitBinary = GitSourceControl.AccessSettings().GetBinaryPath();
379 Объявляет — const FString PathToProjectDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
380 Объявляет — TArray<FString> InfoMessages;
381 Объявляет — TArray<FString> ErrorMessages;
384 Вызывает GitSourceControlUtils::RunCommand(TEXT("init"), PathToGitBinary, PathToProjectDir, TArray<FString>(), TArray<FString>(), InfoMessages, ErrorMessages)
386 Если (!RemoteUrl.IsEmpty())
388   Объявляет — TArray<FString> Parameters;
389   Вызывает Parameters.Add(TEXT("add origin"))
390   Вызывает Parameters.Add(RemoteUrl.ToString())
391   Вызывает GitSourceControlUtils::RunCommand(TEXT("remote"), PathToGitBinary, PathToProjectDir, Parameters, TArray<FString>(), InfoMessages, ErrorMessages)
395 Вызывает GitSourceControl.GetProvider().CheckRepositoryStatus(PathToGitBinary)
396 Если (GitSourceControl.GetProvider().IsAvailable())
399   Объявляет — TArray<FString> ProjectFiles;
400   Вызывает ProjectFiles.Add(FPaths::GetProjectFilePath())
401   Вызывает ProjectFiles.Add(FPaths::ProjectConfigDir())
402   Вызывает ProjectFiles.Add(FPaths::ProjectContentDir())
403   Если (FPaths::DirectoryExists(FPaths::GameSourceDir()))
405     Вызывает ProjectFiles.Add(FPaths::GameSourceDir())
407   Если (bAutoCreateGitIgnore)
410     Объявляет — const FString GitIgnoreFilename = FPaths::Combine(FPaths::ProjectDir(), TEXT(".gitignore"));
411     Объявляет — const FString GitIgnoreContent = TEXT("Binaries\nDerivedDataCache\nIntermediate\nSaved\n.vscode\n.vs\n*.VC.db\n*.opensdf\n*.opendb\n*.sdf\n*.sln\n*.suo\n*.xcodeproj\n*.xcworkspace");
412     Если (FFileHelper::SaveStringToFile(GitIgnoreContent, *GitIgnoreFilename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
414       Вызывает ProjectFiles.Add(GitIgnoreFilename)
417   Если (bAutoCreateReadme)
420     Объявляет — const FString ReadmeFilename = FPaths::Combine(FPaths::ProjectDir(), TEXT("README.md"));
421     Если (FFileHelper::SaveStringToFile(ReadmeContent.ToString(), *ReadmeFilename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
423       Вызывает ProjectFiles.Add(ReadmeFilename)
426   Если (bAutoCreateGitAttributes)
429     Вызывает GitSourceControlUtils::RunCommand(TEXT("lfs install"), PathToGitBinary, PathToProjectDir, TArray<FString>(), TArray<FString>(), InfoMessages, ErrorMessages)
432     Объявляет — const FString GitAttributesFilename = FPaths::Combine(FPaths::ProjectDir(), TEXT(".gitattributes"));
433     Объявляет — const FString GitAttributesContent = TEXT("Content/** filter=lfs diff=lfs merge=lfs -text\n");
434     Если (FFileHelper::SaveStringToFile(GitAttributesContent, *GitAttributesFilename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
436       Вызывает ProjectFiles.Add(GitAttributesFilename)
441   Вызывает LaunchMarkForAddOperation(ProjectFiles)
445 Возвращает FReply::Handled()
```

<a id="sym-151151"></a>

## SGitSourceControlSettings::LaunchMarkForAddOperation

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 449 · function

```
void SGitSourceControlSettings::LaunchMarkForAddOperation(const TArray<FString> & InFiles)
```

AST · строки 449–462

```
451 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>("GitSourceControl");
452 Объявляет — TSharedRef<FMarkForAdd, ESPMode::ThreadSafe> MarkForAddOperation = ISourceControlOperation::Create<FMarkForAdd>();
453 Объявляет — ECommandResult::Type Result = GitSourceControl.GetProvider().Execute(MarkForAddOperation, InFiles, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SGitSourceControlSettings::OnSourceControlOperationComplete));
454 Если (Result == ECommandResult::Succeeded)
456   Вызывает DisplayInProgressNotification(MarkForAddOperation)
458 Иначе
460   Вызывает DisplayFailureNotification(MarkForAddOperation)
```

<a id="sym-151152"></a>

## SGitSourceControlSettings::LaunchCheckInOperation

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 465 · function

```
void SGitSourceControlSettings::LaunchCheckInOperation()
```

AST · строки 465–479

```
467 Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> CheckInOperation = ISourceControlOperation::Create<FCheckIn>();
468 Вызывает CheckInOperation->SetDescription(InitialCommitMessage)
469 Объявляет — FGitSourceControlModule& GitSourceControl = FModuleManager::LoadModuleChecked<FGitSourceControlModule>("GitSourceControl");
470 Объявляет — ECommandResult::Type Result = GitSourceControl.GetProvider().Execute(CheckInOperation, TArray<FString>(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SGitSourceControlSettings::OnSourceControlOperationComplete));
471 Если (Result == ECommandResult::Succeeded)
473   Вызывает DisplayInProgressNotification(CheckInOperation)
475 Иначе
477   Вызывает DisplayFailureNotification(CheckInOperation)
```

<a id="sym-151153"></a>

## SGitSourceControlSettings::OnSourceControlOperationComplete

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 482 · function

```
void SGitSourceControlSettings::OnSourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 482–501

```
484 Вызывает RemoveInProgressNotification()
487 Если (InResult == ECommandResult::Succeeded)
489   Вызывает DisplaySuccessNotification(InOperation)
491 Иначе
493   Вызывает DisplayFailureNotification(InOperation)
496 Если ((InOperation->GetName() == "MarkForAdd") && (InResult == ECommandResult::Succeeded) && bAutoInitialCommit)
499   Вызывает LaunchCheckInOperation()
```

<a id="sym-151154"></a>

## SGitSourceControlSettings::DisplayInProgressNotification

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 505 · function

```
void SGitSourceControlSettings::DisplayInProgressNotification(const FSourceControlOperationRef & InOperation)
```

AST · строки 505–516

```
507 Объявляет — FNotificationInfo Info(InOperation->GetInProgressString());
508 Записывает в Info.bFireAndForget значение false
509 Записывает в Info.ExpireDuration значение 0.0f
510 Записывает в Info.FadeOutDuration значение 1.0f
511 Записывает в OperationInProgressNotification значение FSlateNotificationManager::Get().AddNotification(Info)
512 Если (OperationInProgressNotification.IsValid())
514   Вызывает OperationInProgressNotification.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-151155"></a>

## SGitSourceControlSettings::RemoveInProgressNotification

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 519 · function

```
void SGitSourceControlSettings::RemoveInProgressNotification()
```

AST · строки 519–526

```
521 Если (OperationInProgressNotification.IsValid())
523   Вызывает OperationInProgressNotification.Pin()->ExpireAndFadeout()
524   Вызывает OperationInProgressNotification.Reset()
```

<a id="sym-151156"></a>

## SGitSourceControlSettings::DisplaySuccessNotification

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 529 · function

```
void SGitSourceControlSettings::DisplaySuccessNotification(const FSourceControlOperationRef & InOperation)
```

AST · строки 529–536

```
531 Объявляет — const FText NotificationText = FText::Format(LOCTEXT("InitialCommit_Success", "{0} operation was successfull!"), FText::FromName(InOperation->GetName()));
532 Объявляет — FNotificationInfo Info(NotificationText);
533 Записывает в Info.bUseSuccessFailIcons значение true
534 Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("NotificationList.SuccessImage"))
535 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-151157"></a>

## SGitSourceControlSettings::DisplayFailureNotification

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 539 · function

```
void SGitSourceControlSettings::DisplayFailureNotification(const FSourceControlOperationRef & InOperation)
```

AST · строки 539–545

```
541 Объявляет — const FText NotificationText = FText::Format(LOCTEXT("InitialCommit_Failure", "Error: {0} operation failed!"), FText::FromName(InOperation->GetName()));
542 Объявляет — FNotificationInfo Info(NotificationText);
543 Записывает в Info.ExpireDuration значение 8.0f
544 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-151158"></a>

## SGitSourceControlSettings::OnCheckedCreateGitIgnore

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 547 · function

```
void SGitSourceControlSettings::OnCheckedCreateGitIgnore(ECheckBoxState NewCheckedState)
```

AST · строки 547–550

```
549 Записывает в bAutoCreateGitIgnore значение (NewCheckedState == ECheckBoxState::Checked)
```

<a id="sym-151159"></a>

## SGitSourceControlSettings::OnCheckedCreateReadme

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 552 · function

```
void SGitSourceControlSettings::OnCheckedCreateReadme(ECheckBoxState NewCheckedState)
```

AST · строки 552–555

```
554 Записывает в bAutoCreateReadme значение (NewCheckedState == ECheckBoxState::Checked)
```

<a id="sym-151160"></a>

## SGitSourceControlSettings::GetAutoCreateReadme

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 557 · function

```
bool SGitSourceControlSettings::GetAutoCreateReadme() const
```

AST · строки 557–560

```
559 Возвращает bAutoCreateReadme
```

<a id="sym-151161"></a>

## SGitSourceControlSettings::OnReadmeContentCommited

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 562 · function

```
void SGitSourceControlSettings::OnReadmeContentCommited(const FText & InText,ETextCommit::Type InCommitType)
```

Выполняет присваивание ReadmeContent из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 562–565

```
564 Записывает в ReadmeContent значение InText
```

<a id="sym-151162"></a>

## SGitSourceControlSettings::GetReadmeContent

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 567 · function

```
FText SGitSourceControlSettings::GetReadmeContent() const
```

AST · строки 567–570

```
569 Возвращает ReadmeContent
```

<a id="sym-151163"></a>

## SGitSourceControlSettings::OnCheckedCreateGitAttributes

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 572 · function

```
void SGitSourceControlSettings::OnCheckedCreateGitAttributes(ECheckBoxState NewCheckedState)
```

AST · строки 572–575

```
574 Записывает в bAutoCreateGitAttributes значение (NewCheckedState == ECheckBoxState::Checked)
```

<a id="sym-151164"></a>

## SGitSourceControlSettings::OnCheckedInitialCommit

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 577 · function

```
void SGitSourceControlSettings::OnCheckedInitialCommit(ECheckBoxState NewCheckedState)
```

AST · строки 577–580

```
579 Записывает в bAutoInitialCommit значение (NewCheckedState == ECheckBoxState::Checked)
```

<a id="sym-151165"></a>

## SGitSourceControlSettings::OnInitialCommitMessageCommited

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 582 · function

```
void SGitSourceControlSettings::OnInitialCommitMessageCommited(const FText & InText,ETextCommit::Type InCommitType)
```

Выполняет присваивание InitialCommitMessage из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 582–585

```
584 Записывает в InitialCommitMessage значение InText
```

<a id="sym-151166"></a>

## SGitSourceControlSettings::GetInitialCommitMessage

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 587 · function

```
FText SGitSourceControlSettings::GetInitialCommitMessage() const
```

AST · строки 587–590

```
589 Возвращает InitialCommitMessage
```

<a id="sym-151167"></a>

## SGitSourceControlSettings::OnRemoteUrlCommited

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 592 · function

```
void SGitSourceControlSettings::OnRemoteUrlCommited(const FText & InText,ETextCommit::Type InCommitType)
```

Выполняет присваивание RemoteUrl из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 592–595

```
594 Записывает в RemoteUrl значение InText
```

<a id="sym-151168"></a>

## SGitSourceControlSettings::GetRemoteUrl

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.cpp, строка 597 · function

```
FText SGitSourceControlSettings::GetRemoteUrl() const
```

AST · строки 597–600

```
599 Возвращает RemoteUrl
```

<a id="sym-151169"></a>

## SGitSourceControlSettings::SLATE_BEGIN_ARGS

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 17 · function

```
SGitSourceControlSettings::SLATE_BEGIN_ARGS(SGitSourceControlSettings)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-151170"></a>

## SGitSourceControlSettings::Construct

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 23 · prototype

```
void SGitSourceControlSettings::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0152.md#sym-151141)

<a id="sym-151171"></a>

## SGitSourceControlSettings::~SGitSourceControlSettings

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 25 · prototype

```
SGitSourceControlSettings::~SGitSourceControlSettings()
```

[Разбор связанной реализации](symbols-0152.md#sym-151142)

<a id="sym-151172"></a>

## SGitSourceControlSettings::GetBinaryPathString

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 30 · prototype

```
FString SGitSourceControlSettings::GetBinaryPathString() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151143)

Комментарий исходника

```
Delegates to get Git binary path from/to settings
```

<a id="sym-151173"></a>

## SGitSourceControlSettings::OnBinaryPathPicked

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 31 · prototype

```
void SGitSourceControlSettings::OnBinaryPathPicked(const FString & PickedPath) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151144)

<a id="sym-151174"></a>

## SGitSourceControlSettings::GetPathToRepositoryRoot

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 34 · prototype

```
FText SGitSourceControlSettings::GetPathToRepositoryRoot() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151145)

Комментарий исходника

```
Delegate to get repository root, user name and email from provider
```

<a id="sym-151175"></a>

## SGitSourceControlSettings::GetUserName

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 35 · prototype

```
FText SGitSourceControlSettings::GetUserName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151146)

<a id="sym-151176"></a>

## SGitSourceControlSettings::GetUserEmail

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 36 · prototype

```
FText SGitSourceControlSettings::GetUserEmail() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151147)

<a id="sym-151177"></a>

## SGitSourceControlSettings::CanInitializeGitRepository

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 38 · prototype

```
EVisibility SGitSourceControlSettings::CanInitializeGitRepository() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151148)

<a id="sym-151178"></a>

## SGitSourceControlSettings::CanInitializeGitLfs

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 39 · prototype

```
bool SGitSourceControlSettings::CanInitializeGitLfs() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151149)

<a id="sym-151179"></a>

## SGitSourceControlSettings::OnClickedInitializeGitRepository

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 42 · prototype

```
FReply SGitSourceControlSettings::OnClickedInitializeGitRepository()
```

[Разбор связанной реализации](symbols-0152.md#sym-151150)

Комментарий исходника

```
Delegate to initialize a new Git repository
```

<a id="sym-151180"></a>

## SGitSourceControlSettings::OnCheckedCreateGitIgnore

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 44 · prototype

```
void SGitSourceControlSettings::OnCheckedCreateGitIgnore(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0152.md#sym-151158)

<a id="sym-151181"></a>

## SGitSourceControlSettings::OnCheckedCreateReadme

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 48 · prototype

```
void SGitSourceControlSettings::OnCheckedCreateReadme(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0152.md#sym-151159)

Комментарий исходника

```
Delegates to create a README.md file
```

<a id="sym-151182"></a>

## SGitSourceControlSettings::GetAutoCreateReadme

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 49 · prototype

```
bool SGitSourceControlSettings::GetAutoCreateReadme() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151160)

<a id="sym-151183"></a>

## SGitSourceControlSettings::OnReadmeContentCommited

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 51 · prototype

```
void SGitSourceControlSettings::OnReadmeContentCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0152.md#sym-151161)

<a id="sym-151184"></a>

## SGitSourceControlSettings::GetReadmeContent

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 52 · prototype

```
FText SGitSourceControlSettings::GetReadmeContent() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151162)

<a id="sym-151185"></a>

## SGitSourceControlSettings::OnCheckedCreateGitAttributes

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 55 · prototype

```
void SGitSourceControlSettings::OnCheckedCreateGitAttributes(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0152.md#sym-151163)

<a id="sym-151186"></a>

## SGitSourceControlSettings::OnCheckedInitialCommit

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 58 · prototype

```
void SGitSourceControlSettings::OnCheckedInitialCommit(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0152.md#sym-151164)

<a id="sym-151187"></a>

## SGitSourceControlSettings::OnInitialCommitMessageCommited

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 60 · prototype

```
void SGitSourceControlSettings::OnInitialCommitMessageCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0152.md#sym-151165)

<a id="sym-151188"></a>

## SGitSourceControlSettings::GetInitialCommitMessage

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 61 · prototype

```
FText SGitSourceControlSettings::GetInitialCommitMessage() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151166)

<a id="sym-151189"></a>

## SGitSourceControlSettings::OnRemoteUrlCommited

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 64 · prototype

```
void SGitSourceControlSettings::OnRemoteUrlCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0152.md#sym-151167)

<a id="sym-151190"></a>

## SGitSourceControlSettings::GetRemoteUrl

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 65 · prototype

```
FText SGitSourceControlSettings::GetRemoteUrl() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151168)

<a id="sym-151191"></a>

## SGitSourceControlSettings::LaunchMarkForAddOperation

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 69 · prototype

```
void SGitSourceControlSettings::LaunchMarkForAddOperation(const TArray<FString> & InFiles)
```

[Разбор связанной реализации](symbols-0152.md#sym-151151)

Комментарий исходника

```
Launch initial asynchronous add and commit operations
```

<a id="sym-151192"></a>

## SGitSourceControlSettings::LaunchCheckInOperation

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 70 · prototype

```
void SGitSourceControlSettings::LaunchCheckInOperation()
```

[Разбор связанной реализации](symbols-0152.md#sym-151152)

<a id="sym-151193"></a>

## SGitSourceControlSettings::OnSourceControlOperationComplete

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 73 · prototype

```
void SGitSourceControlSettings::OnSourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0152.md#sym-151153)

Комментарий исходника

```
Delegate called when a source control operation has completed
```

<a id="sym-151194"></a>

## SGitSourceControlSettings::DisplayInProgressNotification

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 78 · prototype

```
void SGitSourceControlSettings::DisplayInProgressNotification(const FSourceControlOperationRef & InOperation)
```

[Разбор связанной реализации](symbols-0152.md#sym-151154)

<a id="sym-151195"></a>

## SGitSourceControlSettings::RemoveInProgressNotification

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 79 · prototype

```
void SGitSourceControlSettings::RemoveInProgressNotification()
```

[Разбор связанной реализации](symbols-0152.md#sym-151155)

<a id="sym-151196"></a>

## SGitSourceControlSettings::DisplaySuccessNotification

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 80 · prototype

```
void SGitSourceControlSettings::DisplaySuccessNotification(const FSourceControlOperationRef & InOperation)
```

[Разбор связанной реализации](symbols-0152.md#sym-151156)

<a id="sym-151197"></a>

## SGitSourceControlSettings::DisplayFailureNotification

Plugins/Developer/GitSourceControl/Source/GitSourceControl/Private/SGitSourceControlSettings.h, строка 81 · prototype

```
void SGitSourceControlSettings::DisplayFailureNotification(const FSourceControlOperationRef & InOperation)
```

[Разбор связанной реализации](symbols-0152.md#sym-151157)

<a id="sym-151198"></a>

## IMPLEMENT_MODULE

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FKDevelopSourceCodeAccessModule,KDevelopSourceCodeAccess)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-151199"></a>

## FKDevelopSourceCodeAccessModule::StartupModule

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessModule.cpp, строка 9 · function

```
void FKDevelopSourceCodeAccessModule::StartupModule()
```

AST · строки 9–15

```
11 Вызывает KDevelopSourceCodeAccessor.Startup()
14 Вызывает IModularFeatures::Get().RegisterModularFeature(TEXT("SourceCodeAccessor"), &KDevelopSourceCodeAccessor )
```

<a id="sym-151200"></a>

## FKDevelopSourceCodeAccessModule::ShutdownModule

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessModule.cpp, строка 17 · function

```
void FKDevelopSourceCodeAccessModule::ShutdownModule()
```

AST · строки 17–23

```
20 Вызывает IModularFeatures::Get().UnregisterModularFeature(TEXT("SourceCodeAccessor"), &KDevelopSourceCodeAccessor)
22 Вызывает KDevelopSourceCodeAccessor.Shutdown()
```

<a id="sym-151201"></a>

## FKDevelopSourceCodeAccessModule::GetAccessor

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessModule.cpp, строка 25 · function

```
FKDevelopSourceCodeAccessor & FKDevelopSourceCodeAccessModule::GetAccessor()
```

Границы Ctags · строки 25–28

```
27 Возвращает KDevelopSourceCodeAccessor
```

<a id="sym-151202"></a>

## FKDevelopSourceCodeAccessModule::StartupModule

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessModule.h, строка 12 · prototype

```
void FKDevelopSourceCodeAccessModule::StartupModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151199)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-151203"></a>

## FKDevelopSourceCodeAccessModule::ShutdownModule

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessModule.h, строка 13 · prototype

```
void FKDevelopSourceCodeAccessModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151200)

<a id="sym-151204"></a>

## FKDevelopSourceCodeAccessModule::GetAccessor

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessModule.h, строка 15 · prototype

```
FKDevelopSourceCodeAccessor & FKDevelopSourceCodeAccessModule::GetAccessor()
```

[Разбор связанной реализации](symbols-0152.md#sym-151201)

<a id="sym-151205"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogKDevelopAccessor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-151206"></a>

## FKDevelopSourceCodeAccessor::Startup

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 13 · function

```
void FKDevelopSourceCodeAccessor::Startup()
```

Передаёт управление GetSolutionPath без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–20

```
16 Вызывает GetSolutionPath()
```

<a id="sym-151207"></a>

## FKDevelopSourceCodeAccessor::Shutdown

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 22 · function

```
void FKDevelopSourceCodeAccessor::Shutdown()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-151208"></a>

## FKDevelopSourceCodeAccessor::OpenSolution

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 26 · function

```
bool FKDevelopSourceCodeAccessor::OpenSolution()
```

AST · строки 26–30

```
28 Объявляет — FString SolutionPath = GetSolutionPath();
29 Возвращает OpenSolutionAtPath(SolutionPath)
```

<a id="sym-151209"></a>

## FKDevelopSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 32 · function

```
bool FKDevelopSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

AST · строки 32–61

```
34 Если (IsIDERunning())
37   Вызывает STUBBED("OpenSolution: KDevelop is running, use qdbus to open the project within session?")
38   Возвращает false
41 Объявляет — FString SolutionPath = InSolutionPath;
42 Если (!SolutionPath.EndsWith(TEXT(".kdev4")))
44   Обновляет SolutionPath операцией += с TEXT(".kdev4")
47 Объявляет — FString IDEPath;
48 Если (!CanRunKDevelop(IDEPath))
50   Вызывает UE_LOGF(LogKDevelopAccessor, Warning, "FKDevelopSourceCodeAccessor::OpenSourceFiles: cannot find kdevelop binary")
51   Возвращает false
54 Объявляет — FProcHandle Proc = FPlatformProcess::CreateProc(*IDEPath, *SolutionPath, true, false, false, nullptr, 0, nullptr, nullptr);
55 Если (Proc.IsValid())
57   Вызывает FPlatformProcess::CloseProc(Proc)
58   Возвращает true
60 Возвращает false
```

<a id="sym-151210"></a>

## FKDevelopSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 63 · function

```
bool FKDevelopSourceCodeAccessor::DoesSolutionExist() const
```

AST · строки 63–68

```
65 Объявляет — FString SolutionPath = GetSolutionPath();
66 Вызывает UE_LOGF(LogKDevelopAccessor, Display, "SolutionPath: %ls", *SolutionPath)
67 Возвращает FPaths::FileExists(SolutionPath)
```

<a id="sym-151211"></a>

## FKDevelopSourceCodeAccessor::CanRunKDevelop

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 70 · function

```
bool FKDevelopSourceCodeAccessor::CanRunKDevelop(FString & OutPath) const
```

AST · строки 70–75

```
73 Записывает в OutPath значение TEXT("/usr/bin/kdevelop")
74 Возвращает FPaths::FileExists(OutPath)
```

<a id="sym-151212"></a>

## FKDevelopSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 77 · function

```
bool FKDevelopSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

AST · строки 77–88

```
79 Если (IsIDERunning())
82   Вызывает STUBBED("OpenSourceFiles: KDevelop is running, use qdbus")
83   Возвращает false
86 Вызывает STUBBED("FKDevelopSourceCodeAccessor::OpenSourceFiles")
87 Возвращает false
```

<a id="sym-151213"></a>

## FKDevelopSourceCodeAccessor::AddSourceFiles

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 90 · function

```
bool FKDevelopSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–93

```
92 Возвращает false
```

<a id="sym-151214"></a>

## FKDevelopSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 95 · function

```
bool FKDevelopSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber)
```

AST · строки 95–117

```
98 Если (LineNumber == 0)
100   Операция — LineNumber++
102 Если (ColumnNumber == 0)
104   Операция — ColumnNumber++
108 Если (IsIDERunning())
111   Вызывает STUBBED("OpenFileAtLine: KDevelop is running, use qdbus")
112   Возвращает false
115 Вызывает STUBBED("FKDevelopSourceCodeAccessor::OpenFileAtLine")
116 Возвращает false
```

<a id="sym-151215"></a>

## FKDevelopSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 119 · function

```
bool FKDevelopSourceCodeAccessor::SaveAllOpenDocuments() const
```

AST · строки 119–123

```
121 Вызывает STUBBED("FKDevelopSourceCodeAccessor::SaveAllOpenDocuments")
122 Возвращает false
```

<a id="sym-151216"></a>

## FKDevelopSourceCodeAccessor::Tick

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 125 · function

```
void FKDevelopSourceCodeAccessor::Tick(const float DeltaTime)
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-151217"></a>

## FKDevelopSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 129 · function

```
bool FKDevelopSourceCodeAccessor::CanAccessSourceCode() const
```

AST · строки 129–133

```
131 Объявляет — FString Path;
132 Возвращает CanRunKDevelop(Path)
```

<a id="sym-151218"></a>

## FKDevelopSourceCodeAccessor::GetFName

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 135 · function

```
FName FKDevelopSourceCodeAccessor::GetFName() const
```

Возвращает результат FName с аргументами "KDevelop". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает FName("KDevelop")
```

<a id="sym-151219"></a>

## FKDevelopSourceCodeAccessor::GetNameText

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 140 · function

```
FText FKDevelopSourceCodeAccessor::GetNameText() const
```

Возвращает результат LOCTEXT с аргументами "KDevelopDisplayName", "KDevelop 4.x". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает LOCTEXT("KDevelopDisplayName", "KDevelop 4.x")
```

<a id="sym-151220"></a>

## FKDevelopSourceCodeAccessor::GetDescriptionText

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 145 · function

```
FText FKDevelopSourceCodeAccessor::GetDescriptionText() const
```

Возвращает результат LOCTEXT с аргументами "KDevelopDisplayDesc", "Open source code files in KDevelop 4.x". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает LOCTEXT("KDevelopDisplayDesc", "Open source code files in KDevelop 4.x")
```

<a id="sym-151221"></a>

## FKDevelopSourceCodeAccessor::IsIDERunning

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 150 · function

```
bool FKDevelopSourceCodeAccessor::IsIDERunning()
```

AST · строки 150–155

```
153 Вызывает STUBBED("FKDevelopSourceCodeAccessor::IsIDERunning")
154 Возвращает false
```

<a id="sym-151222"></a>

## FKDevelopSourceCodeAccessor::GetSolutionPath

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.cpp, строка 157 · function

```
FString FKDevelopSourceCodeAccessor::GetSolutionPath() const
```

AST · строки 157–174

```
159 Если (IsInGameThread())
161   Записывает в CachedSolutionPath значение FPaths::ProjectDir()
163   Если (!FUProjectDictionary::GetDefault().IsForeignProject(CachedSolutionPath))
165     Записывает в CachedSolutionPath значение FPaths::Combine(FPaths::RootDir(), TEXT("UnrealEditor.kdev4"))
167   Иначе
169     Объявляет — FString BaseName = FApp::HasProjectName() ? FApp::GetProjectName() : FPaths::GetBaseFilename(CachedSolutionPath);
170     Записывает в CachedSolutionPath значение FPaths::Combine(CachedSolutionPath, BaseName + TEXT(".kdev4"))
173 Возвращает CachedSolutionPath
```

<a id="sym-151223"></a>

## FKDevelopSourceCodeAccessor::Startup

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 10 · prototype

```
void FKDevelopSourceCodeAccessor::Startup()
```

[Разбор связанной реализации](symbols-0152.md#sym-151206)

Комментарий исходника

```
Initialise internal systems, register delegates etc.
```

<a id="sym-151224"></a>

## FKDevelopSourceCodeAccessor::Shutdown

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 13 · prototype

```
void FKDevelopSourceCodeAccessor::Shutdown()
```

[Разбор связанной реализации](symbols-0152.md#sym-151207)

Комментарий исходника

```
Shut down internal systems, unregister delegates etc.
```

<a id="sym-151225"></a>

## FKDevelopSourceCodeAccessor::RefreshAvailability

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 16 · function

```
void FKDevelopSourceCodeAccessor::RefreshAvailability()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-151226"></a>

## FKDevelopSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 17 · prototype

```
bool FKDevelopSourceCodeAccessor::CanAccessSourceCode() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151217)

<a id="sym-151227"></a>

## FKDevelopSourceCodeAccessor::GetFName

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 18 · prototype

```
FName FKDevelopSourceCodeAccessor::GetFName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151218)

<a id="sym-151228"></a>

## FKDevelopSourceCodeAccessor::GetNameText

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 19 · prototype

```
FText FKDevelopSourceCodeAccessor::GetNameText() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151219)

<a id="sym-151229"></a>

## FKDevelopSourceCodeAccessor::GetDescriptionText

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 20 · prototype

```
FText FKDevelopSourceCodeAccessor::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151220)

<a id="sym-151230"></a>

## FKDevelopSourceCodeAccessor::OpenSolution

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 21 · prototype

```
bool FKDevelopSourceCodeAccessor::OpenSolution()
```

[Разбор связанной реализации](symbols-0152.md#sym-151208)

<a id="sym-151231"></a>

## FKDevelopSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 22 · prototype

```
bool FKDevelopSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

[Разбор связанной реализации](symbols-0152.md#sym-151209)

<a id="sym-151232"></a>

## FKDevelopSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 23 · prototype

```
bool FKDevelopSourceCodeAccessor::DoesSolutionExist() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151210)

<a id="sym-151233"></a>

## FKDevelopSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 24 · prototype

```
bool FKDevelopSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber=0)
```

[Разбор связанной реализации](symbols-0152.md#sym-151214)

<a id="sym-151234"></a>

## FKDevelopSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 25 · prototype

```
bool FKDevelopSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

[Разбор связанной реализации](symbols-0152.md#sym-151212)

<a id="sym-151235"></a>

## FKDevelopSourceCodeAccessor::AddSourceFiles

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 26 · prototype

```
bool FKDevelopSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

[Разбор связанной реализации](symbols-0152.md#sym-151213)

<a id="sym-151236"></a>

## FKDevelopSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 27 · prototype

```
bool FKDevelopSourceCodeAccessor::SaveAllOpenDocuments() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151215)

<a id="sym-151237"></a>

## FKDevelopSourceCodeAccessor::Tick

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 28 · prototype

```
void FKDevelopSourceCodeAccessor::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0152.md#sym-151216)

<a id="sym-151238"></a>

## FKDevelopSourceCodeAccessor::CanRunKDevelop

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 36 · prototype

```
bool FKDevelopSourceCodeAccessor::CanRunKDevelop(FString & OutPath) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151211)

Комментарий исходника

```
Tests if KDevelop is present and returns path to it
```

<a id="sym-151239"></a>

## FKDevelopSourceCodeAccessor::IsIDERunning

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 39 · prototype

```
bool FKDevelopSourceCodeAccessor::IsIDERunning()
```

[Разбор связанной реализации](symbols-0152.md#sym-151221)

Комментарий исходника

```
Check if KDevelop is already running
```

<a id="sym-151240"></a>

## FKDevelopSourceCodeAccessor::GetSolutionPath

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/Private/KDevelopSourceCodeAccessor.h, строка 42 · prototype

```
FString FKDevelopSourceCodeAccessor::GetSolutionPath() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151222)

Комментарий исходника

```
Gets solution path
```

<a id="sym-151241"></a>

## IMPLEMENT_MODULE

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(F10XSourceCodeAccessModule,N10XSourceCodeAccess)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-151242"></a>

## F10XSourceCodeAccessModule::F10XSourceCodeAccessModule

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessModule.cpp, строка 11 · function

```
F10XSourceCodeAccessModule::F10XSourceCodeAccessModule()
```

AST · строки 11–14

```
12 Инициализирует — : SourceCodeAccessor(MakeShareable(new F10XSourceCodeAccessor()))
13 Пустое тело функции.
```

<a id="sym-151243"></a>

## F10XSourceCodeAccessModule::StartupModule

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessModule.cpp, строка 16 · function

```
void F10XSourceCodeAccessModule::StartupModule()
```

AST · строки 16–21

```
18 Вызывает SourceCodeAccessor->Startup()
20 Вызывает IModularFeatures::Get().RegisterModularFeature(TEXT("SourceCodeAccessor"), &SourceCodeAccessor.Get() )
```

<a id="sym-151244"></a>

## F10XSourceCodeAccessModule::ShutdownModule

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessModule.cpp, строка 23 · function

```
void F10XSourceCodeAccessModule::ShutdownModule()
```

AST · строки 23–28

```
25 Вызывает IModularFeatures::Get().UnregisterModularFeature(TEXT("SourceCodeAccessor"), &SourceCodeAccessor.Get())
27 Вызывает SourceCodeAccessor->Shutdown()
```

<a id="sym-151245"></a>

## F10XSourceCodeAccessModule::GetAccessor

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessModule.cpp, строка 30 · function

```
F10XSourceCodeAccessor & F10XSourceCodeAccessModule::GetAccessor()
```

Возвращает результат SourceCodeAccessor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–33

```
32 Возвращает SourceCodeAccessor.Get()
```

<a id="sym-151246"></a>

## F10XSourceCodeAccessModule::F10XSourceCodeAccessModule

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessModule.h, строка 13 · prototype

```
F10XSourceCodeAccessModule::F10XSourceCodeAccessModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151242)

<a id="sym-151247"></a>

## F10XSourceCodeAccessModule::StartupModule

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessModule.h, строка 16 · prototype

```
void F10XSourceCodeAccessModule::StartupModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151243)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-151248"></a>

## F10XSourceCodeAccessModule::ShutdownModule

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessModule.h, строка 17 · prototype

```
void F10XSourceCodeAccessModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151244)

<a id="sym-151249"></a>

## F10XSourceCodeAccessModule::GetAccessor

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessModule.h, строка 19 · prototype

```
F10XSourceCodeAccessor & F10XSourceCodeAccessModule::GetAccessor()
```

[Разбор связанной реализации](symbols-0152.md#sym-151245)

<a id="sym-151250"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogVSCodeAccessor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-151251"></a>

## F10XSourceCodeAccessor::GetSolutionPath

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 26 · function

```
const FString & F10XSourceCodeAccessor::GetSolutionPath() const
```

Границы Ctags · строки 26–52

```
28 Объявляет — FScopeLock Lock(&CachedSolutionPathCriticalSection);
30 Если (CachedSolutionPath.IsEmpty() && IsInGameThread())
32   Объявляет — FString PrimaryProjectPath;
33   Если (!FFileHelper::LoadFileToString(PrimaryProjectPath, *(FPaths::EngineIntermediateDir() / TEXT("ProjectFiles") / TEXT("PrimaryProjectPath.txt"))))
35     Объявляет — const FProjectDescriptor* CurrentProject = IProjectManager::Get().GetCurrentProject();
36     Объявляет — const FString ProjectDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
38     Если ((CurrentProject == nullptr || CurrentProject->Modules.Num() == 0) || !FUProjectDictionary::GetDefault().IsForeignProject(ProjectDir))
40       Записывает в PrimaryProjectPath значение FPaths::RootDir() / TEXT("UE5")
42     Иначе
44       Объявляет — const FString BaseName = FApp::HasProjectName() ? FApp::GetProjectName() : FPaths::GetBaseFilename(ProjectDir);
45       Записывает в PrimaryProjectPath значение ProjectDir / BaseName
48   Записывает в CachedSolutionPath значение PrimaryProjectPath + TEXT(".sln")
51 Возвращает CachedSolutionPath
```

<a id="sym-151252"></a>

## F10XSourceCodeAccessor::Startup

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 54 · function

```
void F10XSourceCodeAccessor::Startup()
```

AST · строки 54–58

```
56 Вызывает GetSolutionPath()
57 Вызывает RefreshAvailability()
```

<a id="sym-151253"></a>

## F10XSourceCodeAccessor::RefreshAvailability

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 60 · function

```
void F10XSourceCodeAccessor::RefreshAvailability()
```

AST · строки 60–93

```
62 Ветка препроцессора — #if PLATFORM_WINDOWS
63   Объявляет — FString IDEPath;
65   Объявляет — const TCHAR* ClassesKey = TEXT("SOFTWARE\\Classes\\PureDevSoftware.10x.1\\shell\\open\\");
66   Объявляет — const TCHAR* InstallDirKey = TEXT("SOFTWARE\\PureDevSoftware\\10x\\");
69   Если (FWindowsPlatformMisc::QueryRegKey(HKEY_CURRENT_USER, ClassesKey, TEXT(""), IDEPath) || FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, ClassesKey, TEXT(""), IDEPath))
73     Объявляет — FString PatternString(TEXT("\"(.*)\" \".*\""));
74     Объявляет — FRegexPattern Pattern(PatternString);
75     Объявляет — FRegexMatcher Matcher(Pattern, IDEPath);
76     Если (Matcher.FindNext())
78       Записывает в IDEPath значение Matcher.GetCaptureGroup(1)
82   Иначе
82     Если (FWindowsPlatformMisc::QueryRegKey(HKEY_CURRENT_USER, InstallDirKey, TEXT("InstallDir"), IDEPath) || FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, InstallDirKey, TEXT("InstallDir"), IDEPath))
85       Записывает в IDEPath значение FPaths::Combine(IDEPath, TEXT("10x.exe"))
88   Если (FPaths::FileExists(IDEPath))
90     Записывает в ApplicationFilePath значение IDEPath
```

<a id="sym-151254"></a>

## F10XSourceCodeAccessor::Shutdown

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 95 · function

```
void F10XSourceCodeAccessor::Shutdown()
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-151255"></a>

## F10XSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 99 · function

```
bool F10XSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

AST · строки 99–115

```
101 Если (CanAccessSourceCode())
103   Объявляет — FString SolutionDir = GetSolutionPath();
104   Объявляет — TArray<FString> Args;
106   Перебор — for (const FString& SourcePath : AbsoluteSourcePaths)
108     Вызывает Args.Add(SourcePath)
111   Возвращает Launch(Args)
114 Возвращает false
```

<a id="sym-151256"></a>

## F10XSourceCodeAccessor::AddSourceFiles

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 117 · function

```
bool F10XSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–121

```
120 Возвращает true
```

<a id="sym-151257"></a>

## F10XSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 123 · function

```
bool F10XSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber)
```

AST · строки 123–139

```
125 Если (CanAccessSourceCode())
128   Записывает в LineNumber значение FMath::Max(LineNumber - 1, 0)
129   Записывает в ColumnNumber значение FMath::Max(ColumnNumber - 1, 0)
131   Объявляет — TArray<FString> Args;
132   Вызывает Args.Add(GetSolutionPath())
133   Вызывает Args.Add(FullPath)
134   Вызывает Args.Add(FString::Printf(TEXT("N10X.Editor.SetCursorPos((%d,%d))"), ColumnNumber, LineNumber))
135   Возвращает Launch(Args)
138 Возвращает false
```

<a id="sym-151258"></a>

## F10XSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 141 · function

```
bool F10XSourceCodeAccessor::CanAccessSourceCode() const
```

AST · строки 141–145

```
144 Возвращает !ApplicationFilePath.IsEmpty()
```

<a id="sym-151259"></a>

## F10XSourceCodeAccessor::GetFName

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 147 · function

```
FName F10XSourceCodeAccessor::GetFName() const
```

Возвращает результат FName с аргументами "10X Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает FName("10X Editor")
```

<a id="sym-151260"></a>

## F10XSourceCodeAccessor::GetNameText

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 152 · function

```
FText F10XSourceCodeAccessor::GetNameText() const
```

Возвращает результат LOCTEXT с аргументами "10XDisplayName", "10X Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает LOCTEXT("10XDisplayName", "10X Editor")
```

<a id="sym-151261"></a>

## F10XSourceCodeAccessor::GetDescriptionText

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 157 · function

```
FText F10XSourceCodeAccessor::GetDescriptionText() const
```

Возвращает результат LOCTEXT с аргументами "10XDisplayDesc", "Open source code files in the 10X Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает LOCTEXT("10XDisplayDesc", "Open source code files in the 10X Editor")
```

<a id="sym-151262"></a>

## F10XSourceCodeAccessor::Tick

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 162 · function

```
void F10XSourceCodeAccessor::Tick(const float DeltaTime)
```

AST · строки 162–164

```
163 Пустое тело функции.
```

<a id="sym-151263"></a>

## F10XSourceCodeAccessor::OpenSolution

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 166 · function

```
bool F10XSourceCodeAccessor::OpenSolution()
```

AST · строки 166–174

```
168 Если (CanAccessSourceCode())
170   Возвращает OpenSolutionAtPath(GetSolutionPath())
173 Возвращает false
```

<a id="sym-151264"></a>

## F10XSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 176 · function

```
bool F10XSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

AST · строки 176–193

```
178 Если (CanAccessSourceCode())
180   Объявляет — FString SolutionPath = InSolutionPath;
182   Если (!SolutionPath.EndsWith(G10XWorkspaceExtension))
184     Записывает в SolutionPath значение SolutionPath + G10XWorkspaceExtension
187   Объявляет — TArray<FString> Args;
188   Вызывает Args.Add(SolutionPath)
189   Возвращает Launch(Args)
192 Возвращает false
```

<a id="sym-151265"></a>

## F10XSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 195 · function

```
bool F10XSourceCodeAccessor::DoesSolutionExist() const
```

AST · строки 195–198

```
197 Возвращает FPaths::FileExists(GetSolutionPath())
```

<a id="sym-151266"></a>

## F10XSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 200 · function

```
bool F10XSourceCodeAccessor::SaveAllOpenDocuments() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 200–203

```
202 Возвращает true
```

<a id="sym-151267"></a>

## F10XSourceCodeAccessor::Launch

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.cpp, строка 205 · function

```
bool F10XSourceCodeAccessor::Launch(const TArray<FString> & InArgs)
```

AST · строки 205–222

```
207 Если (CanAccessSourceCode())
209   Объявляет — FString ArgsString;
210   Перебор — for (const FString& Arg : InArgs)
212     Вызывает ArgsString.Append(FString::Printf(TEXT("\"%s\""), *Arg))
213     Вызывает ArgsString.Append(TEXT(" "))
216   Объявляет — uint32 ProcessID;
217   Объявляет — FProcHandle hProcess = FPlatformProcess::CreateProc(*ApplicationFilePath, *ArgsString, true, false, false, &ProcessID, 0, nullptr, nullptr, nullptr);
218   Возвращает hProcess.IsValid()
221 Возвращает false
```

<a id="sym-151268"></a>

## F10XSourceCodeAccessor::F10XSourceCodeAccessor

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 9 · function

```
F10XSourceCodeAccessor::F10XSourceCodeAccessor()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-151269"></a>

## F10XSourceCodeAccessor::Startup

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 13 · prototype

```
void F10XSourceCodeAccessor::Startup()
```

[Разбор связанной реализации](symbols-0152.md#sym-151252)

<a id="sym-151270"></a>

## F10XSourceCodeAccessor::Shutdown

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 14 · prototype

```
void F10XSourceCodeAccessor::Shutdown()
```

[Разбор связанной реализации](symbols-0152.md#sym-151254)

<a id="sym-151271"></a>

## F10XSourceCodeAccessor::RefreshAvailability

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 17 · prototype

```
void F10XSourceCodeAccessor::RefreshAvailability()
```

[Разбор связанной реализации](symbols-0152.md#sym-151253)

Комментарий исходника

```
ISourceCodeAccessor implementation
```

<a id="sym-151272"></a>

## F10XSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 18 · prototype

```
bool F10XSourceCodeAccessor::CanAccessSourceCode() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151258)

<a id="sym-151273"></a>

## F10XSourceCodeAccessor::GetFName

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 19 · prototype

```
FName F10XSourceCodeAccessor::GetFName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151259)

<a id="sym-151274"></a>

## F10XSourceCodeAccessor::GetNameText

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 20 · prototype

```
FText F10XSourceCodeAccessor::GetNameText() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151260)

<a id="sym-151275"></a>

## F10XSourceCodeAccessor::GetDescriptionText

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 21 · prototype

```
FText F10XSourceCodeAccessor::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151261)

<a id="sym-151276"></a>

## F10XSourceCodeAccessor::OpenSolution

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 22 · prototype

```
bool F10XSourceCodeAccessor::OpenSolution()
```

[Разбор связанной реализации](symbols-0152.md#sym-151263)

<a id="sym-151277"></a>

## F10XSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 23 · prototype

```
bool F10XSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

[Разбор связанной реализации](symbols-0152.md#sym-151264)

<a id="sym-151278"></a>

## F10XSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 24 · prototype

```
bool F10XSourceCodeAccessor::DoesSolutionExist() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151265)

<a id="sym-151279"></a>

## F10XSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 25 · prototype

```
bool F10XSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber=0)
```

[Разбор связанной реализации](symbols-0152.md#sym-151257)

<a id="sym-151280"></a>

## F10XSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 26 · prototype

```
bool F10XSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

[Разбор связанной реализации](symbols-0152.md#sym-151255)

<a id="sym-151281"></a>

## F10XSourceCodeAccessor::AddSourceFiles

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 27 · prototype

```
bool F10XSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

[Разбор связанной реализации](symbols-0152.md#sym-151256)

<a id="sym-151282"></a>

## F10XSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 28 · prototype

```
bool F10XSourceCodeAccessor::SaveAllOpenDocuments() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151266)

<a id="sym-151283"></a>

## F10XSourceCodeAccessor::Tick

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 29 · prototype

```
void F10XSourceCodeAccessor::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0152.md#sym-151262)

<a id="sym-151284"></a>

## F10XSourceCodeAccessor::GetSolutionPath

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 37 · prototype

```
const FString & F10XSourceCodeAccessor::GetSolutionPath() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151251)

<a id="sym-151285"></a>

## F10XSourceCodeAccessor::Launch

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/Private/N10XSourceCodeAccessor.h, строка 39 · prototype

```
bool F10XSourceCodeAccessor::Launch(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0152.md#sym-151267)

<a id="sym-151286"></a>

## UGlobalNamingTokens::UGlobalNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 13 · function

```
UGlobalNamingTokens::UGlobalNamingTokens()
```

Выполняет присваивание Namespace из GlobalNamespace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в Namespace значение GlobalNamespace
```

<a id="sym-151287"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 18 · function

```
void UGlobalNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

AST · строки 18–188

```
20 Вызывает Tokens.Add({ TEXT("project"), LOCTEXT("ProjectName", "Project Name"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([]() { return FText::FromString(FApp::GetProjectName()); }) })
28 Вызывает Tokens.Add({ TEXT("user"), LOCTEXT("UserName", "User Name"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([]() { return FText::FromString(FApp::GetSessionOwner()); }) })
37 Вызывает Tokens.Add({ TEXT("source"), LOCTEXT("Source", "Source"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([]() { return FText::GetEmpty(); }) })
45 Вызывает Tokens.Add({ TEXT("yyyy"), LOCTEXT("Year4Digit", "Year (4 digit)"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { return FText::FromString(FString::Printf(TEXT("%04d"), GetCurrentDateTime().GetYear())); }) })
53 Вызывает Tokens.Add({ TEXT("yy"), LOCTEXT("Year2Digit", "Year (2 digit)"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { return FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetYear() % 100)); }) })
61 Вызывает Tokens.Add({ TEXT("Mmm"), LOCTEXT("MonthPascalCase", "3-character Month (Pascal Case)"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { const FString MonthName = GetCurrentDateTime().ToFormattedString(TEXT("%b")); return FText::FromString(MonthName.Left(1).ToUpper() + MonthName.Mid(1).ToLower()); }) })
70 Вызывает Tokens.Add({ TEXT("MMM"), LOCTEXT("MonthUpperCase", "3-character Month (UPPERCASE)"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { const FString MonthName = GetCurrentDateTime().ToFormattedString(TEXT("%b")); return FText::FromString(MonthName.ToUpper()); }) })
79 Вызывает Tokens.Add({ TEXT("mmm"), LOCTEXT("MonthLowerCase", "3-character Month (lowercase)"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { const FString MonthName = GetCurrentDateTime().ToFormattedString(TEXT("%b")); return FText::FromString(MonthName.ToLower()); }) })
88 Вызывает Tokens.Add({ TEXT("mm"), LOCTEXT("Month2Digit", "Month (2 digit)"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { return FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetMonth())); }) })
96 Вызывает Tokens.Add({ TEXT("Ddd"), LOCTEXT("DayPascalCase", "3-character Day (Pascal Case)"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { const FString DayName = GetCurrentDateTime().ToFormattedString(TEXT("%a")); return FText::FromString(DayName.Left(1).ToUpper() + DayName.Mid(1).ToLower()); }) })
105 Вызывает Tokens.Add({ TEXT("DDD"), LOCTEXT("DayUpperCase", "3-character Day (UPPERCASE)"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { const FString DayName = GetCurrentDateTime().ToFormattedString(TEXT("%a")); return FText::FromString(DayName.ToUpper()); }) })
114 Вызывает Tokens.Add({ TEXT("ddd"), LOCTEXT("DayLowerCase", "3-character Day (lowercase)"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { const FString DayName = GetCurrentDateTime().ToFormattedString(TEXT("%a")); return FText::FromString(DayName.ToLower()); }) })
123 Вызывает Tokens.Add({ TEXT("dd"), LOCTEXT("Day2Digit", "Day (2 digit)"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { return FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetDay())); }) })
131 Вызывает Tokens.Add({ TEXT("ampm"), LOCTEXT("AMPMLowerCase", "am or pm (lowercase)"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { const FString AMPM = GetCurrentDateTime().ToFormattedString(TEXT("%P")); return FText::FromString(AMPM); }) })
140 Вызывает Tokens.Add({ TEXT("AMPM"), LOCTEXT("AMPMUpperCase", "AM or PM (UPPERCASE)"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { const FString AMPM = GetCurrentDateTime().ToFormattedString(TEXT("%p")); return FText::FromString(AMPM); }) })
149 Вызывает Tokens.Add({ TEXT("12h"), LOCTEXT("Hour12", "Hour (12)"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { return FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetHour12())); }) })
157 Вызывает Tokens.Add({ TEXT("24h"), LOCTEXT("Hour24", "Hour (24)"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { return FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetHour())); }) })
165 Вызывает Tokens.Add({ TEXT("min"), LOCTEXT("Minute", "Minute"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { return FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetMinute())); }) })
173 Вызывает Tokens.Add({ TEXT("sec"), LOCTEXT("Second", "Second"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { return FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetSecond())); }) })
181 Вызывает Tokens.Add({ TEXT("ms"), LOCTEXT("Millisecond", "Millisecond"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { return FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetMillisecond())); }) })
```

<a id="sym-151288"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0102

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 23 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0102()
```

Лямбда AST · строки 23–25

```
23 Захват лямбды — []
24 Возвращает FText::FromString(FApp::GetProjectName())
```

<a id="sym-151289"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0202

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 31 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0202()
```

Лямбда AST · строки 31–33

```
31 Захват лямбды — []
32 Возвращает FText::FromString(FApp::GetSessionOwner())
```

<a id="sym-151290"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0302

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 40 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0302()
```

Лямбда AST · строки 40–42

```
40 Захват лямбды — []
41 Возвращает FText::GetEmpty()
```

<a id="sym-151291"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0402

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 48 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0402()
```

Лямбда AST · строки 48–50

```
48 Захват лямбды — [this]
49 Возвращает FText::FromString(FString::Printf(TEXT("%04d"), GetCurrentDateTime().GetYear()))
```

<a id="sym-151292"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0502

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 56 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0502()
```

Лямбда AST · строки 56–58

```
56 Захват лямбды — [this]
57 Возвращает FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetYear() % 100))
```

<a id="sym-151293"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0602

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 64 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0602()
```

Лямбда AST · строки 64–67

```
64 Захват лямбды — [this]
65 Объявляет — const FString MonthName = GetCurrentDateTime().ToFormattedString(TEXT("%b"));
66 Возвращает FText::FromString(MonthName.Left(1).ToUpper() + MonthName.Mid(1).ToLower())
```

<a id="sym-151294"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0702

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 73 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0702()
```

Лямбда AST · строки 73–76

```
73 Захват лямбды — [this]
74 Объявляет — const FString MonthName = GetCurrentDateTime().ToFormattedString(TEXT("%b"));
75 Возвращает FText::FromString(MonthName.ToUpper())
```

<a id="sym-151295"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0802

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 82 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0802()
```

Лямбда AST · строки 82–85

```
82 Захват лямбды — [this]
83 Объявляет — const FString MonthName = GetCurrentDateTime().ToFormattedString(TEXT("%b"));
84 Возвращает FText::FromString(MonthName.ToLower())
```

<a id="sym-151296"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0902

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 91 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0902()
```

Лямбда AST · строки 91–93

```
91 Захват лямбды — [this]
92 Возвращает FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetMonth()))
```

<a id="sym-151297"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0a02

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 99 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0a02()
```

Лямбда AST · строки 99–102

```
99 Захват лямбды — [this]
100 Объявляет — const FString DayName = GetCurrentDateTime().ToFormattedString(TEXT("%a"));
101 Возвращает FText::FromString(DayName.Left(1).ToUpper() + DayName.Mid(1).ToLower())
```

<a id="sym-151298"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0b02

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 108 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0b02()
```

Лямбда AST · строки 108–111

```
108 Захват лямбды — [this]
109 Объявляет — const FString DayName = GetCurrentDateTime().ToFormattedString(TEXT("%a"));
110 Возвращает FText::FromString(DayName.ToUpper())
```

<a id="sym-151299"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0c02

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 117 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0c02()
```

Лямбда AST · строки 117–120

```
117 Захват лямбды — [this]
118 Объявляет — const FString DayName = GetCurrentDateTime().ToFormattedString(TEXT("%a"));
119 Возвращает FText::FromString(DayName.ToLower())
```

<a id="sym-151300"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0d02

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 126 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0d02()
```

Лямбда AST · строки 126–128

```
126 Захват лямбды — [this]
127 Возвращает FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetDay()))
```

<a id="sym-151301"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0e02

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 134 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0e02()
```

Лямбда AST · строки 134–137

```
134 Захват лямбды — [this]
135 Объявляет — const FString AMPM = GetCurrentDateTime().ToFormattedString(TEXT("%P"));
136 Возвращает FText::FromString(AMPM)
```

<a id="sym-151302"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0f02

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 143 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f0f02()
```

Лямбда AST · строки 143–146

```
143 Захват лямбды — [this]
144 Объявляет — const FString AMPM = GetCurrentDateTime().ToFormattedString(TEXT("%p"));
145 Возвращает FText::FromString(AMPM)
```

<a id="sym-151303"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f1002

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 152 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f1002()
```

Лямбда AST · строки 152–154

```
152 Захват лямбды — [this]
153 Возвращает FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetHour12()))
```

<a id="sym-151304"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f1102

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 160 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f1102()
```

Лямбда AST · строки 160–162

```
160 Захват лямбды — [this]
161 Возвращает FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetHour()))
```

<a id="sym-151305"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f1202

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 168 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f1202()
```

Лямбда AST · строки 168–170

```
168 Захват лямбды — [this]
169 Возвращает FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetMinute()))
```

<a id="sym-151306"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f1302

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 176 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f1302()
```

Лямбда AST · строки 176–178

```
176 Захват лямбды — [this]
177 Возвращает FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetSecond()))
```

<a id="sym-151307"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f1402

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/GlobalNamingTokens.cpp, строка 184 · function

```
UGlobalNamingTokens::OnCreateDefaultTokens::__anond6681a5f1402()
```

Лямбда AST · строки 184–186

```
184 Захват лямбды — [this]
185 Возвращает FText::FromString(FString::Printf(TEXT("%02d"), GetCurrentDateTime().GetMillisecond()))
```

<a id="sym-151308"></a>

## FNamingTokenData::FNamingTokenData

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokenData.cpp, строка 7 · function

```
FNamingTokenData::FNamingTokenData(const FString & InTokenKey)
```

AST · строки 7–11

```
9 Записывает в TokenKey значение InTokenKey
10 Записывает в DisplayName значение FText::FromString(InTokenKey)
```

<a id="sym-151309"></a>

## FNamingTokenData::FNamingTokenData

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokenData.cpp, строка 13 · function

```
FNamingTokenData::FNamingTokenData(const FString & InTokenKey,const FText & InTokenDisplayName,const FTokenProcessorDelegateNative & InTokenProcessor)
```

AST · строки 13–18

```
15 Записывает в DisplayName значение InTokenDisplayName
16 Записывает в TokenKey значение InTokenKey
17 Записывает в TokenProcessorNative значение InTokenProcessor
```

<a id="sym-151310"></a>

## FNamingTokenData::FNamingTokenData

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokenData.cpp, строка 20 · function

```
FNamingTokenData::FNamingTokenData(const FString & InTokenKey,const FText & InTokenDisplayName,const FText & InTokenDescription,const FTokenProcessorDelegateNative & InTokenProcessor)
```

AST · строки 20–24

```
21 Инициализирует — : FNamingTokenData(InTokenKey, InTokenDisplayName, InTokenProcessor)
23 Записывает в Description значение InTokenDescription
```

<a id="sym-151311"></a>

## FNamingTokenData::Equals

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokenData.cpp, строка 26 · function

```
bool FNamingTokenData::Equals(const FNamingTokenData & Other,bool bCaseSensitive) const
```

Возвращает результат TokenKey.Equals с аргументами Other.TokenKey, bCaseSensitive ? ESearchCase::CaseSensitive : ESearchCase::IgnoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает TokenKey.Equals(Other.TokenKey, bCaseSensitive ? ESearchCase::CaseSensitive : ESearchCase::IgnoreCase)
```

<a id="sym-151312"></a>

## FNamingTokenData::operator ==

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokenData.cpp, строка 31 · function

```
bool FNamingTokenData::operator ==(const FNamingTokenData & Other) const
```

Возвращает результат Equals с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает Equals(Other)
```

<a id="sym-151313"></a>

## UNamingTokens::UNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 23 · function

```
UNamingTokens::UNamingTokens()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-151314"></a>

## UNamingTokens::PostInitProperties

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 27 · function

```
void UNamingTokens::PostInitProperties()
```

AST · строки 27–31

```
29 Вызывает UObject::PostInitProperties()
30 Вызывает CreateDefaultTokens()
```

<a id="sym-151315"></a>

## UNamingTokens::GetWorld

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 33 · function

```
UWorld * UNamingTokens::GetWorld() const
```

AST · строки 33–61

```
35 Ветка препроцессора — #if WITH_EDITOR
36   Если (GEditor)
38     Если (const FWorldContext* PIEWorldContext = GEditor->GetPIEWorldContext())
40       Возвращает PIEWorldContext->World()
43     Возвращает GEditor->GetEditorWorldContext(false).World()
46   Если (IsValid(GWorld))
48     Возвращает GWorld
52 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
54   Если (WorldContext.WorldType == EWorldType::Game)
56     Возвращает WorldContext.World()
60 Возвращает nullptr
```

<a id="sym-151316"></a>

## UNamingTokens::Validate

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 63 · function

```
void UNamingTokens::Validate() const
```

AST · строки 63–86

```
67 Объявляет — FText ErrorMessage;
68 Если (!UE::NamingTokens::Utils::ValidateName(Namespace, ErrorMessage))
70   Вызывает UE_LOGF(LogNamingTokens, Error, "NamingTokens Namespace '%ls' has an invalid name. This should be corrected by the owner of this namespace. Error: %ls", *Namespace, *ErrorMessage.ToString())
76 Объявляет — const TArray<FNamingTokenData> AllTokens = GetAllTokens();
77 Перебор — for (const FNamingTokenData& TokenData : AllTokens)
79   Объявляет — FText ErrorMessage;
80   Если (!UE::NamingTokens::Utils::ValidateName(TokenData.TokenKey, ErrorMessage))
82     Вызывает UE_LOGF(LogNamingTokens, Error, "NamingTokens Token '%ls' under namespace '%ls' has an invalid name. This should be corrected by the owner of this namespace. Error: %ls", *TokenData.TokenKey, *Namespace, *ErrorMessage.ToString())
```

<a id="sym-151317"></a>

## UNamingTokens::CreateDefaultTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 88 · function

```
void UNamingTokens::CreateDefaultTokens()
```

AST · строки 88–92

```
90 Вызывает DefaultTokens.Empty()
91 Вызывает OnCreateDefaultTokens(DefaultTokens)
```

<a id="sym-151318"></a>

## UNamingTokens::PostEditChangeProperty

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 95 · function

```
void UNamingTokens::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 95–102

```
97 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
98 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UNamingTokens, TestTokenInput))
100   Вызывает EvaluateTestToken()
```

<a id="sym-151319"></a>

## UNamingTokens::EvaluateTestToken

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 104 · function

```
void UNamingTokens::EvaluateTestToken()
```

AST · строки 104–108

```
106 Объявляет — const FNamingTokenResultData ResultData = EvaluateTokenText(TestTokenInput);
107 Записывает в TestTokenResult значение ResultData.EvaluatedText
```

<a id="sym-151320"></a>

## UNamingTokens::OnCreateDefaultTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 111 · function

```
void UNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-151321"></a>

## UNamingTokens::EvaluateTokenText

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 115 · function

```
FNamingTokenResultData UNamingTokens::EvaluateTokenText(const FText & InTokenText,const TArray<UObject * > & InContexts)
```

AST · строки 115–121

```
117 Объявляет — FNamingTokensEvaluationData EvaluationData;
118 Вызывает EvaluationData.Initialize()
119 Записывает в EvaluationData.Contexts значение InContexts
120 Возвращает EvaluateTokenText(InTokenText, EvaluationData)
```

<a id="sym-151322"></a>

## UNamingTokens::EvaluateTokenText

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 123 · function

```
FNamingTokenResultData UNamingTokens::EvaluateTokenText(const FText & InTokenText,const FNamingTokensEvaluationData & InEvaluationData)
```

AST · строки 123–251

```
125 Вызывает PreEvaluate(InEvaluationData)
127 Объявляет — FNamingTokenResultData Result;
128 Записывает в Result.OriginalText значение InTokenText
130 Объявляет — const FString NormalizedString = InEvaluationData.bNormalizeInput ? UE::NamingTokens::Utils::Private::NormalizeTokenString(InTokenText.ToString()) : InTokenText.ToString();
131 Объявляет — FText FormattedText = InEvaluationData.bNormalizeInput ? FText::FromString(NormalizedString) : InTokenText;
134 Объявляет — const TArray<FString> UnprocessedTokens = UE::NamingTokens::Utils::GetTokenKeysFromString(NormalizedString, false);
136 Объявляет — TSet<FNamingTokenData> DefaultTokensSet(GetDefaultTokens());
137 Объявляет — TSet<FNamingTokenData> CustomTokenSet(CustomTokens);
139 Объявляет — TSet<FString, FLocKeySetFuncs> CheckedKeys;
141 Перебор — for (const FString& TokenKeyWithNamespace : UnprocessedTokens)
143   Объявляет — const FString TokenNamespace = UE::NamingTokens::Utils::GetNamespaceFromTokenKey(TokenKeyWithNamespace);
144   Если (TokenNamespace.IsEmpty() || TokenNamespace == Namespace)
147     Объявляет — const FString TokenKey = UE::NamingTokens::Utils::RemoveNamespaceFromTokenKey(TokenKeyWithNamespace);
149     Если (CheckedKeys.Contains(TokenKey))
151       Переходит к следующей итерации — continue;
153     Вызывает CheckedKeys.Add(TokenKey)
155     Объявляет — const FNamingTokenData* SelectedToken = nullptr;
157     Объявляет — FNamingTokenData NamingTokenKeyData(TokenKey);
161     Если (FNamingTokenData* DefaultToken = DefaultTokensSet.Find(NamingTokenKeyData))
163       Записывает в SelectedToken значение DefaultToken
165     Иначе
165       Если (FNamingTokenData* CustomToken = CustomTokenSet.Find(NamingTokenKeyData))
167         Записывает в SelectedToken значение CustomToken
169       Иначе
172         Перебор — for (const TTuple<FGuid, TArray<FNamingTokenData>>& ExternalTokenKeyPair : ExternalTokens)
174           Если (const FNamingTokenData* ExternalToken = ExternalTokenKeyPair.Value.FindByKey(NamingTokenKeyData))
176             Записывает в SelectedToken значение ExternalToken
177             Выходит из ближайшего цикла или switch — break;
184     Если (!SelectedToken && !InEvaluationData.bForceCaseSensitive)
186       Объявляет — constexpr bool bCaseSensitive = false;
187       Если (FNamingTokenData* DefaultToken = DefaultTokens.FindByPredicate([&NamingTokenKeyData](const FNamingTokenData& NamingToken) { return NamingToken.Equals(NamingTokenKeyData, bCaseSensitive); }))
192         Записывает в SelectedToken значение DefaultToken
194       Иначе
194         Если (FNamingTokenData* CustomToken = CustomTokens.FindByPredicate([&NamingTokenKeyData](const FNamingTokenData& NamingToken) { return NamingToken.Equals(NamingTokenKeyData, bCaseSensitive); }))
199           Записывает в SelectedToken значение CustomToken
201         Иначе
203           Перебор — for (const TTuple<FGuid, TArray<FNamingTokenData>>& ExternalTokenKeyPair : ExternalTokens)
205             Если (const FNamingTokenData* ExternalToken = ExternalTokenKeyPair.Value.FindByPredicate([&NamingTokenKeyData](const FNamingTokenData& ExternalTokenKeyPairValue) { return NamingTokenKeyData.Equals(ExternalTokenKeyPairValue, bCaseSensitive); }))
211               Записывает в SelectedToken значение ExternalToken
212               Выходит из ближайшего цикла или switch — break;
218     Объявляет — FNamingTokenValueData ValueData;
222     Если (SelectedToken)
226       Объявляет — const FString NamespaceToCheck = InEvaluationData.bForceCaseSensitive ? FString() : TokenNamespace;
227       Записывает в ValueData.TokenValue значение ProcessToken(*SelectedToken, NamespaceToCheck, TokenKey, FormattedText)
228       Записывает в ValueData.bWasEvaluated значение true
230       Записывает в ValueData.TokenKey значение SelectedToken->TokenKey
231       Записывает в ValueData.TokenNamespace значение Namespace
233     Иначе
235       Записывает в ValueData.TokenValue значение FText::GetEmpty()
236       Записывает в ValueData.bWasEvaluated значение false
238       Записывает в ValueData.TokenKey значение TokenKey
239       Записывает в ValueData.TokenNamespace значение TokenNamespace
242     Вызывает Result.TokenValues.Add(MoveTemp(ValueData))
246 Записывает в Result.EvaluatedText значение FormattedText
248 Вызывает PostEvaluate(Result)
250 Возвращает Result
```

<a id="sym-151323"></a>

## UNamingTokens::EvaluateTokenText::__anon71140a2e0102

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 188 · function

```
UNamingTokens::EvaluateTokenText::__anon71140a2e0102(const FNamingTokenData& NamingToken)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [&NamingTokenKeyData]
189 Возвращает NamingToken.Equals(NamingTokenKeyData, bCaseSensitive)
```

<a id="sym-151324"></a>

## UNamingTokens::EvaluateTokenText::__anon71140a2e0202

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 195 · function

```
UNamingTokens::EvaluateTokenText::__anon71140a2e0202(const FNamingTokenData& NamingToken)
```

Лямбда AST · строки 195–197

```
194 Захват лямбды — [&NamingTokenKeyData]
196 Возвращает NamingToken.Equals(NamingTokenKeyData, bCaseSensitive)
```

<a id="sym-151325"></a>

## UNamingTokens::EvaluateTokenText::__anon71140a2e0302

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 207 · function

```
UNamingTokens::EvaluateTokenText::__anon71140a2e0302(const FNamingTokenData& ExternalTokenKeyPairValue)
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — [&NamingTokenKeyData]
208 Возвращает NamingTokenKeyData.Equals(ExternalTokenKeyPairValue, bCaseSensitive)
```

<a id="sym-151326"></a>

## UNamingTokens::GetFormattedTokensStringForDisplay

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 253 · function

```
FString UNamingTokens::GetFormattedTokensStringForDisplay() const
```

AST · строки 253–270

```
255 Объявляет — FString FormattedTokensString;
257 Перебор — for (const FNamingTokenData& Token : GetDefaultTokens())
259   Обновляет FormattedTokensString операцией += с FString::Printf(TEXT("%s - %s\n"), *UE::NamingTokens::Utils::CreateFormattedToken(Token), *Token.DisplayName.ToString())
263 Перебор — for (const FNamingTokenData& Token : CustomTokens)
265   Обновляет FormattedTokensString операцией += с FString::Printf(TEXT("%s - %s\n"), *UE::NamingTokens::Utils::CreateFormattedToken(Token), *Token.DisplayName.ToString())
269 Возвращает FormattedTokensString
```

<a id="sym-151327"></a>

## UNamingTokens::GetDefaultTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 272 · function

```
const TArray<FNamingTokenData> & UNamingTokens::GetDefaultTokens() const
```

Границы Ctags · строки 272–276

```
275 Возвращает DefaultTokens
```

<a id="sym-151328"></a>

## UNamingTokens::GetCustomTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 278 · function

```
const TArray<FNamingTokenData> & UNamingTokens::GetCustomTokens() const
```

Границы Ctags · строки 278–281

```
280 Возвращает CustomTokens
```

<a id="sym-151329"></a>

## UNamingTokens::RegisterExternalTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 283 · function

```
TArray<FNamingTokenData> & UNamingTokens::RegisterExternalTokens(FGuid & OutGuid)
```

Границы Ctags · строки 283–287

```
285 Записывает в OutGuid значение FGuid::NewGuid()
286 Возвращает ExternalTokens.Add(OutGuid)
```

<a id="sym-151330"></a>

## UNamingTokens::UnregisterExternalTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 289 · function

```
void UNamingTokens::UnregisterExternalTokens(const FGuid & InGuid)
```

Передаёт управление ExternalTokens.Remove с аргументами InGuid. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает ExternalTokens.Remove(InGuid)
```

<a id="sym-151331"></a>

## UNamingTokens::AreExternalTokensRegistered

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 294 · function

```
bool UNamingTokens::AreExternalTokensRegistered(const FGuid & InGuid) const
```

Возвращает результат ExternalTokens.Contains с аргументами InGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает ExternalTokens.Contains(InGuid)
```

<a id="sym-151332"></a>

## UNamingTokens::GetExternalTokensChecked

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 299 · function

```
TArray<FNamingTokenData> & UNamingTokens::GetExternalTokensChecked(const FGuid & InGuid)
```

Возвращает результат ExternalTokens.FindChecked с аргументами InGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 299–302

```
301 Возвращает ExternalTokens.FindChecked(InGuid)
```

<a id="sym-151333"></a>

## UNamingTokens::GetAllTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 304 · function

```
TArray<FNamingTokenData> UNamingTokens::GetAllTokens() const
```

AST · строки 304–315

```
306 Объявляет — TArray<FNamingTokenData> AllTokens;
307 Вызывает AllTokens.Reserve(DefaultTokens.Num() + CustomTokens.Num())
308 Вызывает AllTokens.Append(DefaultTokens)
309 Вызывает AllTokens.Append(CustomTokens)
310 Перебор — for (const TTuple<FGuid, TArray<FNamingTokenData>>& ExternalTokenKeyPair : ExternalTokens)
312   Вызывает AllTokens.Append(ExternalTokenKeyPair.Value)
314 Возвращает AllTokens
```

<a id="sym-151334"></a>

## UNamingTokens::IsPrivateNamespace

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 317 · function

```
bool UNamingTokens::IsPrivateNamespace() const
```

AST · строки 317–320

```
319 Возвращает bIsPrivateNamespace
```

<a id="sym-151335"></a>

## UNamingTokens::GetCurrentDateTime_Implementation

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 322 · function

```
FDateTime UNamingTokens::GetCurrentDateTime_Implementation() const
```

AST · строки 322–325

```
324 Возвращает CurrentEvaluationData.CurrentDateTime
```

<a id="sym-151336"></a>

## UNamingTokens::PreEvaluate

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 327 · function

```
void UNamingTokens::PreEvaluate(const FNamingTokensEvaluationData & InEvaluationData)
```

AST · строки 327–332

```
329 Записывает в CurrentEvaluationData значение InEvaluationData
330 Вызывает OnPreEvaluate(InEvaluationData)
331 Вызывает OnPreEvaluateEvent.Broadcast(InEvaluationData)
```

<a id="sym-151337"></a>

## UNamingTokens::PostEvaluate

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 334 · function

```
void UNamingTokens::PostEvaluate(const FNamingTokenResultData & InResultData)
```

AST · строки 334–341

```
336 Вызывает OnPostEvaluate()
337 Вызывает OnPostEvaluateEvent.Broadcast(InResultData)
340 Вызывает CurrentEvaluationData.Contexts.Reset()
```

<a id="sym-151338"></a>

## UNamingTokens::OnPreEvaluate_Implementation

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 343 · function

```
void UNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

AST · строки 343–345

```
344 Пустое тело функции.
```

<a id="sym-151339"></a>

## UNamingTokens::OnPostEvaluate_Implementation

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 347 · function

```
void UNamingTokens::OnPostEvaluate_Implementation()
```

AST · строки 347–349

```
348 Пустое тело функции.
```

<a id="sym-151340"></a>

## UNamingTokens::ProcessToken

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 351 · function

```
FText UNamingTokens::ProcessToken(const FNamingTokenData & InToken,const FString & InUserProvidedNamespace,const FString & InUserTokenString,FText & InOutFormattedText)
```

AST · строки 351–384

```
353 Объявляет — const FString FormattedToken = *UE::NamingTokens::Utils::CreateFormattedToken(InToken);
355 Объявляет — FText ProcessedToken = FText::GetEmpty();
357 Если (UFunction* BlueprintFunction = FindBlueprintFunctionForToken(InToken))
359   Объявляет — struct FFunctionParams { FText ReturnValue; } Params;
363   Вызывает this->ProcessEvent(BlueprintFunction, &Params)
364   Записывает в ProcessedToken значение Params.ReturnValue
366 Иначе
366   Если (InToken.TokenProcessorNative.IsBound())
368     Записывает в ProcessedToken значение InToken.TokenProcessorNative.Execute()
370   Иначе
372     Вызывает UE_LOGF(LogNamingTokens, Error, "Could not find function process for token %ls", *FormattedToken)
373     Возвращает ProcessedToken
377 Объявляет — FFormatNamedArguments Args;
378 Вызывает Args.Add(InUserTokenString, ProcessedToken)
379 Вызывает Args.Add(UE::NamingTokens::Utils::CombineNamespaceAndTokenKey(InUserProvidedNamespace.IsEmpty() ? *GetNamespace() : *InUserProvidedNamespace, *InUserTokenString), ProcessedToken)
382 Записывает в InOutFormattedText значение FText::Format(InOutFormattedText, Args)
383 Возвращает ProcessedToken
```

<a id="sym-151341"></a>

## UNamingTokens::FindBlueprintFunctionForToken

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokens.cpp, строка 386 · function

```
UFunction * UNamingTokens::FindBlueprintFunctionForToken(const FNamingTokenData & InTokenData) const
```

AST · строки 386–402

```
388 Объявляет — const FName FunctionName = InTokenData.FunctionName;
389 Если (UFunction* Function = GetClass()->FindFunctionByName(FunctionName))
391   Если (UE::NamingTokens::Utils::ValidateTokenFunction(Function))
393     Возвращает Function
396   Вызывает UE_LOGF(LogNamingTokens, Warning, "Token processor function '%ls' found for token '%ls', but it doesn't have the correct signature", *FunctionName.ToString(), *InTokenData.TokenKey)
401 Возвращает nullptr
```

<a id="sym-151342"></a>

## UNamingTokensEngineSubsystem::GetAllNamespaces

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 20 · function

```
TArray<FString> UNamingTokensEngineSubsystem::GetAllNamespaces(bool bIncludePrivateNamespaces) const
```

AST · строки 20–59

```
22 Объявляет — TSet<FString> DiscoveredNamespaces;
24 Вызывает UE::NamingTokens::Utils::Private::ForEachNamingTokensBlueprint( [bIncludePrivateNamespaces, &DiscoveredNamespaces](const FAssetData& AssetData, const FTopLevelAssetPath& ClassObjectPath) { bool bIsPrivateNamespace = false; AssetData.GetTagValue(UNamingTokens::GetIsPrivateNamespacePropertyName(), bIsPrivateNamespace); if (!bIsPrivateNamespace || bIncludePrivateNamespaces) { FString FoundNamespace; AssetData.GetTagValue(UNamingTokens::GetNamespacePropertyName(), FoundNamespace); DiscoveredNamespaces.Add(FoundNamespace); } })
40 Объявляет — TArray<UClass*> DerivedClasses;
41 Вызывает GetDerivedClasses(UNamingTokens::StaticClass(), DerivedClasses)
42 Перебор — for (const UClass* DerivedClass : DerivedClasses)
44   Объявляет — constexpr EClassFlags InvalidClassFlags = CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Abstract;
45   Если (DerivedClass->IsNative() && !DerivedClass->HasAnyClassFlags(InvalidClassFlags))
47     Объявляет — const UNamingTokens* NamingTokens = CastChecked<UNamingTokens>(DerivedClass->GetDefaultObject());
48     Если (NamingTokens->IsPrivateNamespace() && !bIncludePrivateNamespaces)
50       Переходит к следующей итерации — continue;
53     Объявляет — FString Namespace = NamingTokens->GetNamespace();
54     Вызывает DiscoveredNamespaces.Add(Namespace)
58 Возвращает DiscoveredNamespaces.Array()
```

<a id="sym-151343"></a>

## UNamingTokensEngineSubsystem::GetAllNamespaces::__anonb28f76b30102

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 26 · function

```
UNamingTokensEngineSubsystem::GetAllNamespaces::__anonb28f76b30102(const FAssetData& AssetData, const FTopLevelAssetPath& ClassObjectPath)
```

Лямбда AST · строки 26–37

```
25 Захват лямбды — [bIncludePrivateNamespaces, &DiscoveredNamespaces]
27 Объявляет — bool bIsPrivateNamespace = false;
28 Вызывает AssetData.GetTagValue(UNamingTokens::GetIsPrivateNamespacePropertyName(), bIsPrivateNamespace)
30 Если (!bIsPrivateNamespace || bIncludePrivateNamespaces)
32   Объявляет — FString FoundNamespace;
33   Вызывает AssetData.GetTagValue(UNamingTokens::GetNamespacePropertyName(), FoundNamespace)
35   Вызывает DiscoveredNamespaces.Add(FoundNamespace)
```

<a id="sym-151344"></a>

## UNamingTokensEngineSubsystem::UNamingTokensEngineSubsystem

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 61 · function

```
UNamingTokensEngineSubsystem::UNamingTokensEngineSubsystem()
```

AST · строки 61–64

```
62 Инициализирует — : bIsCacheEnabled(true)
63 Пустое тело функции.
```

<a id="sym-151345"></a>

## UNamingTokensEngineSubsystem::GetNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 66 · function

```
UNamingTokens * UNamingTokensEngineSubsystem::GetNamingTokens(const FString & InNamespace) const
```

AST · строки 66–127

```
69 Объявляет — const FString SanitizedNamespace = UE::NamingTokens::Utils::Private::SanitizeTokenOrNamespace(InNamespace);
70 Объявляет — UNamingTokens* FoundTokens = GetNamingTokenFromCache(SanitizedNamespace, false);
72 Если (FoundTokens)
74   Возвращает FoundTokens
77 Записывает в FoundTokens значение GetNamingTokensNative(SanitizedNamespace)
79 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
80 Объявляет — const IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
84 Вызывает UE::NamingTokens::Utils::Private::ForEachNamingTokensBlueprint( [&SanitizedNamespace, &AssetRegistry, &FoundTokens, this](const FAssetData& AssetData, const FTopLevelAssetPath& ClassObjectPath) { // Now check for the namespace match. FString FoundNamespace; if (AssetData.GetTagValue(UNamingTokens::GetNamespacePropertyName(), FoundNamespace) && FoundNamespace == SanitizedNamespace) { // Allow BP children to overwrite native classes. auto IsAssetChildOfNativeToken = [&AssetRegistry, &SanitizedNamespace](const FTopLevelAssetPath& InAssetPath, const UNamingTokens* InParentTokens) -> bool { check(InParentTokens); if (InParentTokens->GetClass()->IsNative()) { // We need to make sure this BP is a child of the chosen native class. TSet<FTopLevelAssetPath> NativeDerivedClassNames; AssetRegistry.GetDerivedClassNames({ InParentTokens->GetClass()->GetClassPathName() }, {}, NativeDerivedClassNames); if (NativeDerivedClassNames.Contains(InAssetPath)) { UE_LOGF(LogNamingTokens, Log, "Using namespace '%ls' of BP child '%ls' instead of native parent '%ls'.", *SanitizedNamespace, *InAssetPath.ToString(), *InParentTokens->GetClass()->GetName()); return true; } } return false; }; if (!FoundTokens || IsAssetChildOfNativeToken(ClassObjectPath, FoundTokens)) { const TSoftClassPtr<UNamingTokens> SoftClassPath(ClassObjectPath.ToString()); FoundTokens = LoadNamingToken(SoftClassPath, SanitizedNamespace); } else { UE_LOGF(LogNamingTokens, Warning, "Namespace '%ls' exists more than once in class '%ls' and BP asset '%ls'.", *SanitizedNamespace, *FoundTokens->GetClass()->GetName(), *AssetData.PackageName.ToString()); } } })
126 Возвращает FoundTokens
```

<a id="sym-151346"></a>

## UNamingTokensEngineSubsystem::GetNamingTokens::__anonb28f76b30202

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 86 · function

```
UNamingTokensEngineSubsystem::GetNamingTokens::__anonb28f76b30202(const FAssetData& AssetData, const FTopLevelAssetPath& ClassObjectPath)
```

Лямбда AST · строки 86–124

```
85 Захват лямбды — [&SanitizedNamespace, &AssetRegistry, &FoundTokens, this]
88 Объявляет — FString FoundNamespace;
89 Если (AssetData.GetTagValue(UNamingTokens::GetNamespacePropertyName(), FoundNamespace) && FoundNamespace == SanitizedNamespace)
93   Объявляет — auto IsAssetChildOfNativeToken = [&AssetRegistry, &SanitizedNamespace](const FTopLevelAssetPath& InAssetPath, const UNamingTokens* InParentTokens) -> bool { check(InParentTokens); if (InParentTokens->GetClass()->IsNative()) { // We need to make sure this BP is a child of the chosen native class. TSet<FTopLevelAssetPath> NativeDerivedClassNames; AssetRegistry.GetDerivedClassNames({ InParentTokens->GetClass()->GetClassPathName() }, {}, NativeDerivedClassNames); if (NativeDerivedClassNames.Contains(InAssetPath)) { UE_LOGF(LogNamingTokens, Log, "Using namespace '%ls' of BP child '%ls' instead of native parent '%ls'.", *SanitizedNamespace, *InAssetPath.ToString(), *InParentTokens->GetClass()->GetName()); return true; } } return false; };
113   Если (!FoundTokens || IsAssetChildOfNativeToken(ClassObjectPath, FoundTokens))
115     Объявляет — const TSoftClassPtr<UNamingTokens> SoftClassPath(ClassObjectPath.ToString());
116     Записывает в FoundTokens значение LoadNamingToken(SoftClassPath, SanitizedNamespace)
118   Иначе
120     Вызывает UE_LOGF(LogNamingTokens, Warning, "Namespace '%ls' exists more than once in class '%ls' and BP asset '%ls'.", *SanitizedNamespace, *FoundTokens->GetClass()->GetName(), *AssetData.PackageName.ToString())
```

<a id="sym-151347"></a>

## UNamingTokensEngineSubsystem::GetNamingTokens::__anonb28f76b30202::__anonb28f76b30302

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 94 · function

```
bool UNamingTokensEngineSubsystem::GetNamingTokens::__anonb28f76b30202::__anonb28f76b30302(const FTopLevelAssetPath& InAssetPath, const UNamingTokens* InParentTokens)
```

Лямбда AST · строки 94–111

```
93 Захват лямбды — [&AssetRegistry, &SanitizedNamespace]
95 Вызывает check(InParentTokens)
96 Если (InParentTokens->GetClass()->IsNative())
99   Объявляет — TSet<FTopLevelAssetPath> NativeDerivedClassNames;
100   Вызывает AssetRegistry.GetDerivedClassNames({ InParentTokens->GetClass()->GetClassPathName() }, {}, NativeDerivedClassNames)
103   Если (NativeDerivedClassNames.Contains(InAssetPath))
105     Вызывает UE_LOGF(LogNamingTokens, Log, "Using namespace '%ls' of BP child '%ls' instead of native parent '%ls'.", *SanitizedNamespace, *InAssetPath.ToString(), *InParentTokens->GetClass()->GetName())
107     Возвращает true
110 Возвращает false
```

<a id="sym-151348"></a>

## UNamingTokensEngineSubsystem::GetNamingTokensNative

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 129 · function

```
UNamingTokens * UNamingTokensEngineSubsystem::GetNamingTokensNative(const FString & InNamespace) const
```

AST · строки 129–168

```
131 Объявляет — const FString SanitizedNamespace = UE::NamingTokens::Utils::Private::SanitizeTokenOrNamespace(InNamespace);
133 Объявляет — UNamingTokens* FoundTokens = GetNamingTokenFromCache(SanitizedNamespace, true);
134 Если (FoundTokens)
136   Возвращает FoundTokens
139 Объявляет — const UClass* TargetClass = UNamingTokens::StaticClass();
142 Объявляет — constexpr EClassFlags InvalidClassFlags = CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Abstract;
144 Объявляет — TArray<UClass*> DerivedClasses;
145 Вызывает GetDerivedClasses(TargetClass, DerivedClasses)
146 Перебор — for (const UClass* DerivedClass : DerivedClasses)
148   Если (DerivedClass->IsNative() && DerivedClass->IsChildOf(TargetClass) && !DerivedClass->HasAnyClassFlags(InvalidClassFlags) && !DerivedClass->GetName().StartsWith(TEXT("SKEL_")) && !DerivedClass->GetName().StartsWith(TEXT("REINST_")) && DerivedClass->GetDefaultObject<UNamingTokens>()->GetNamespace() == SanitizedNamespace)
155     Если (!FoundTokens)
157       Записывает в FoundTokens значение LoadNamingToken(DerivedClass, SanitizedNamespace)
159     Иначе
161       Вызывает UE_LOGF(LogNamingTokens, Warning, "Namespace '%ls' exists more than once in native class '%ls' and '%ls'.", *SanitizedNamespace, *FoundTokens->GetClass()->GetName(), *DerivedClass->GetName())
167 Возвращает FoundTokens
```

<a id="sym-151349"></a>

## UNamingTokensEngineSubsystem::GetMultipleNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 170 · function

```
TArray<UNamingTokens * > UNamingTokensEngineSubsystem::GetMultipleNamingTokens(const TArray<FString> & InNamespaces) const
```

AST · строки 170–183

```
172 Объявляет — TArray<UNamingTokens*> Result;
173 Объявляет — const TSet<FString> UniqueNamespaces(InNamespaces);
174 Перебор — for (const FString& Namespace : UniqueNamespaces)
176   Если (UNamingTokens* NamingTokens = GetNamingTokens(Namespace))
178     Вызывает Result.Add(NamingTokens)
182 Возвращает Result
```

<a id="sym-151350"></a>

## UNamingTokensEngineSubsystem::EvaluateTokenText

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 185 · function

```
FNamingTokenResultData UNamingTokensEngineSubsystem::EvaluateTokenText(const FText & InTokenText,const FNamingTokenFilterArgs & InFilter,const TArray<UObject * > & InContexts)
```

AST с фрагментами · строки 185–272

```
187 Объявляет — FNamingTokenResultData Result;
189 Объявляет — FText ProcessedTokenText = InTokenText;
190 Записывает в Result.EvaluatedText значение ProcessedTokenText
192 Объявляет — TSet<FString> Namespaces = GetNamingTokenNamespacesFromString(InTokenText.ToString(), InFilter);
194 Объявляет — TArray<FNamingTokenValueData> CompletedNamingTokenValueData;
198 Перебор — for (const TPair<FName, FFilterNamespace>& DelegatePair : FilterNamespaceDelegates)
200   Вызывает DelegatePair.Value.Execute(Namespaces)
203 Вызывает Namespaces.Append(InFilter.AdditionalNamespacesToInclude)
205 Объявляет — FNamingTokensEvaluationData EvaluationData;
206 Вызывает EvaluationData.Initialize()
207 Записывает в EvaluationData.Contexts значение InContexts
208 Записывает в EvaluationData.bForceCaseSensitive значение InFilter.bForceCaseSensitive
209 Записывает в EvaluationData.bNormalizeInput значение InFilter.bNormalizeInput
210 Перебор — for (const FString& Namespace : Namespaces)
212   Фрагмент с неоднозначным синтаксисом — DECLARE_DELEGATE_RetVal_OneParam(UNamingTokens*, FGetNamingTokensFunction, const FString&)
212   Операция — ;
214   Объявляет — FGetNamingTokensFunction GetNamingTokensFunction;
215   Если (InFilter.bNativeOnly)
217     Вызывает GetNamingTokensFunction.BindUObject(this, &UNamingTokensEngineSubsystem::GetNamingTokensNative)
219   Иначе
221     Вызывает GetNamingTokensFunction.BindUObject(this, &UNamingTokensEngineSubsystem::GetNamingTokens)
224   Если (UNamingTokens* NamingTokens = GetNamingTokensFunction.Execute(Namespace))
226     Если (NamingTokens->IsPrivateNamespace() && !InFilter.AdditionalNamespacesToInclude.Contains(Namespace))
228       Переходит к следующей итерации — continue;
231     Записывает в Result значение NamingTokens->EvaluateTokenText(ProcessedTokenText, EvaluationData)
237     Перебор — for (const FNamingTokenValueData& NewTokenValue : Result.TokenValues)
239       Объявляет — bool bReplacedOldValue = false;
241       Перебор — for (FNamingTokenValueData& OldTokenValue : CompletedNamingTokenValueData)
246         Объявляет — const bool bReplacingUnevaluatedToken = !OldTokenValue.bWasEvaluated && NewTokenValue.bWasEvaluated;
247         Объявляет — const ESearchCase::Type SearchCase = bReplacingUnevaluatedToken ? ESearchCase::IgnoreCase : ESearchCase::CaseSensitive;
249         Если (OldTokenValue.TokenKey.Equals(NewTokenValue.TokenKey, SearchCase))
251           Записывает в OldTokenValue значение NewTokenValue
252           Записывает в bReplacedOldValue значение true
253           Выходит из ближайшего цикла или switch — break;
256       Если (!bReplacedOldValue)
259         Вызывает CompletedNamingTokenValueData.Add(NewTokenValue)
263     Записывает в ProcessedTokenText значение Result.EvaluatedText
267 Записывает в Result.OriginalText значение InTokenText
269 Записывает в Result.TokenValues значение MoveTemp(CompletedNamingTokenValueData)
271 Возвращает Result
```

<a id="sym-151351"></a>

## UNamingTokensEngineSubsystem::EvaluateTokenText

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 274 · function

```
FNamingTokenResultData UNamingTokensEngineSubsystem::EvaluateTokenText(const FText & InTokenText,const FNamingTokenFilterArgs & InFilter)
```

Возвращает результат EvaluateTokenText с аргументами InTokenText, InFilter, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает EvaluateTokenText(InTokenText, InFilter, {})
```

<a id="sym-151352"></a>

## UNamingTokensEngineSubsystem::EvaluateTokenString

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 279 · function

```
FNamingTokenResultData UNamingTokensEngineSubsystem::EvaluateTokenString(const FString & InTokenString,const FNamingTokenFilterArgs & InFilter,const TArray<UObject * > & InContexts)
```

AST · строки 279–282

```
281 Возвращает EvaluateTokenText(FText::FromString(InTokenString), InFilter, InContexts)
```

<a id="sym-151353"></a>

## UNamingTokensEngineSubsystem::EvaluateTokenString

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 284 · function

```
FNamingTokenResultData UNamingTokensEngineSubsystem::EvaluateTokenString(const FString & InTokenString,const FNamingTokenFilterArgs & InFilter)
```

Возвращает результат EvaluateTokenString с аргументами InTokenString, InFilter, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает EvaluateTokenString(InTokenString, InFilter, {})
```

<a id="sym-151354"></a>

## UNamingTokensEngineSubsystem::EvaluateTokenList

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 289 · function

```
TArray<FNamingTokenValueData> UNamingTokensEngineSubsystem::EvaluateTokenList(const TArray<FString> & InTokenList,const FNamingTokenFilterArgs & InFilter,const TArray<UObject * > & InContexts)
```

AST · строки 289–299

```
292 Объявляет — const FString TokenStringCombined = FString::JoinBy(InTokenList, TEXT(", "), [](const FString& InToken) { return UE::NamingTokens::Utils::CreateFormattedToken(FNamingTokenData(InToken)); });
297 Объявляет — FNamingTokenResultData Result = EvaluateTokenString(TokenStringCombined, InFilter, InContexts);
298 Возвращает Result.TokenValues
```

<a id="sym-151355"></a>

## UNamingTokensEngineSubsystem::EvaluateTokenList::__anonb28f76b30402

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 294 · function

```
UNamingTokensEngineSubsystem::EvaluateTokenList::__anonb28f76b30402(const FString& InToken)
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — []
295 Возвращает UE::NamingTokens::Utils::CreateFormattedToken(FNamingTokenData(InToken))
```

<a id="sym-151356"></a>

## UNamingTokensEngineSubsystem::EvaluateTokenList

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 301 · function

```
TArray<FNamingTokenValueData> UNamingTokensEngineSubsystem::EvaluateTokenList(const TArray<FString> & InTokenList,const FNamingTokenFilterArgs & InFilter)
```

Возвращает результат EvaluateTokenList с аргументами InTokenList, InFilter, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает EvaluateTokenList(InTokenList, InFilter, {})
```

<a id="sym-151357"></a>

## UNamingTokensEngineSubsystem::RegisterGlobalNamespace

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 306 · function

```
void UNamingTokensEngineSubsystem::RegisterGlobalNamespace(const FString & InNamespace)
```

AST · строки 306–325

```
308 Если (IsGlobalNamespaceRegistered(InNamespace))
310   Объявляет — const FString UnregisterFunctionName = GET_FUNCTION_NAME_CHECKED(UNamingTokensEngineSubsystem, UnregisterGlobalNamespace).ToString();
311   Вызывает UE_LOGF(LogNamingTokens, Error, "NamingTokens Namespace '%ls' is already registered as a global namespace. Call '%ls' first if you wish to overwrite the namespace.", *InNamespace, *UnregisterFunctionName)
313   Завершает вызов без значения
315 Объявляет — FText ErrorMessage;
316 Если (UE::NamingTokens::Utils::ValidateName(InNamespace, ErrorMessage))
318   Вызывает GlobalNamespaces.Add(InNamespace)
320 Иначе
322   Вызывает UE_LOGF(LogNamingTokens, Error, "NamingTokens Namespace '%ls' cannot be registered. Error: %ls", *InNamespace, *ErrorMessage.ToString())
```

<a id="sym-151358"></a>

## UNamingTokensEngineSubsystem::UnregisterGlobalNamespace

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 327 · function

```
void UNamingTokensEngineSubsystem::UnregisterGlobalNamespace(const FString & InNamespace)
```

Передаёт управление GlobalNamespaces.Remove с аргументами InNamespace. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает GlobalNamespaces.Remove(InNamespace)
```

<a id="sym-151359"></a>

## UNamingTokensEngineSubsystem::IsGlobalNamespaceRegistered

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 332 · function

```
bool UNamingTokensEngineSubsystem::IsGlobalNamespaceRegistered(const FString & InNamespace) const
```

Возвращает результат GlobalNamespaces.Contains с аргументами InNamespace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает GlobalNamespaces.Contains(InNamespace)
```

<a id="sym-151360"></a>

## UNamingTokensEngineSubsystem::GetGlobalNamespaces

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 337 · function

```
TArray<FString> UNamingTokensEngineSubsystem::GetGlobalNamespaces() const
```

Возвращает результат GlobalNamespaces.Array без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает GlobalNamespaces.Array()
```

<a id="sym-151361"></a>

## UNamingTokensEngineSubsystem::RegisterNamespaceFilter

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 342 · function

```
void UNamingTokensEngineSubsystem::RegisterNamespaceFilter(const FName OwnerName,FFilterNamespace Delegate)
```

AST · строки 342–345

```
344 Вызывает FilterNamespaceDelegates.Add(OwnerName, MoveTemp(Delegate))
```

<a id="sym-151362"></a>

## UNamingTokensEngineSubsystem::UnregisterNamespaceFilter

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 347 · function

```
void UNamingTokensEngineSubsystem::UnregisterNamespaceFilter(const FName OwnerName)
```

Передаёт управление FilterNamespaceDelegates.Remove с аргументами OwnerName. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает FilterNamespaceDelegates.Remove(OwnerName)
```

<a id="sym-151363"></a>

## UNamingTokensEngineSubsystem::GetNamingTokenNamespacesFromString

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 352 · function

```
TSet<FString> UNamingTokensEngineSubsystem::GetNamingTokenNamespacesFromString(const FString & InTokenString,const FNamingTokenFilterArgs & InFilter) const
```

AST · строки 352–372

```
354 Объявляет — TSet<FString> Namespaces;
356 Объявляет — const FRegexPattern Pattern(FString::Printf(TEXT(R"(\{\s*([a-zA-Z0-9_ ]+)\s*%s\s*[a-zA-Z0-9_ ]+\s*\})"), *UE::NamingTokens::Utils::GetNamespaceDelimiter()));
357 Объявляет — FRegexMatcher Matcher(Pattern, InTokenString);
359 Цикл с условием — while (Matcher.FindNext())
361   Объявляет — const FString Namespace = Matcher.GetCaptureGroup(1);
362   Вызывает Namespaces.Add(Namespace)
366 Если (InFilter.bIncludeGlobal)
368   Вызывает Namespaces.Append(GlobalNamespaces)
371 Возвращает Namespaces
```

<a id="sym-151364"></a>

## UNamingTokensEngineSubsystem::GetFormattedTokensStringForDisplay

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 374 · function

```
FString UNamingTokensEngineSubsystem::GetFormattedTokensStringForDisplay(const FNamingTokenFilterArgs & InFilter) const
```

AST · строки 374–394

```
376 Объявляет — TSet<FString> Namespaces = TSet<FString>(InFilter.AdditionalNamespacesToInclude);
378 Если (InFilter.bIncludeGlobal)
380   Вызывает Namespaces.Append(GlobalNamespaces.Array())
383 Объявляет — FString Result;
385 Перебор — for (const FString& Namespace : Namespaces)
387   Если (const UNamingTokens* NamingTokens = GetNamingTokens(Namespace))
389     Обновляет Result операцией += с NamingTokens->GetFormattedTokensStringForDisplay()
393 Возвращает Result
```

<a id="sym-151365"></a>

## UNamingTokensEngineSubsystem::ClearCachedNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 396 · function

```
void UNamingTokensEngineSubsystem::ClearCachedNamingTokens()
```

AST · строки 396–400

```
398 Объявляет — FScopeLock Lock(&CachedNamingTokensMutex);
399 Вызывает CachedNamingTokens.Empty()
```

<a id="sym-151366"></a>

## UNamingTokensEngineSubsystem::IsCacheEnabled

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 402 · function

```
bool UNamingTokensEngineSubsystem::IsCacheEnabled() const
```

AST · строки 402–405

```
404 Возвращает bIsCacheEnabled
```

<a id="sym-151367"></a>

## UNamingTokensEngineSubsystem::SetCacheEnabled

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 407 · function

```
void UNamingTokensEngineSubsystem::SetCacheEnabled(bool bEnabled)
```

AST · строки 407–414

```
409 Записывает в bIsCacheEnabled значение bEnabled
410 Если (!bIsCacheEnabled)
412   Вызывает ClearCachedNamingTokens()
```

<a id="sym-151368"></a>

## UNamingTokensEngineSubsystem::LoadNamingToken

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 416 · function

```
UNamingTokens * UNamingTokensEngineSubsystem::LoadNamingToken(const TSoftClassPtr<UNamingTokens> & InTokensClass,const FString & InNamespace) const
```

AST · строки 416–435

```
418 Если (const UClass* Class = InTokensClass.LoadSynchronous())
420   Объявляет — UNamingTokens* NamingTokens = NewObject<UNamingTokens>(GetTransientPackage(), Class);
422   Вызывает NamingTokens->Validate()
423   Если (ensure(NamingTokens->GetNamespace() == InNamespace))
425     Объявляет — FScopeLock Lock(&CachedNamingTokensMutex);
426     Если (IsCacheEnabled())
428       Вызывает CachedNamingTokens.Add(InNamespace, NamingTokens)
430     Возвращает NamingTokens
434 Возвращает nullptr
```

<a id="sym-151369"></a>

## UNamingTokensEngineSubsystem::GetNamingTokenFromCache

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEngineSubsystem.cpp, строка 437 · function

```
UNamingTokens * UNamingTokensEngineSubsystem::GetNamingTokenFromCache(const FString & InNamespace,bool bNativeOnly) const
```

AST · строки 437–465

```
439 Объявляет — FScopeLock Lock(&CachedNamingTokensMutex);
440 Объявляет — const FString SanitizedNamespace = UE::NamingTokens::Utils::Private::SanitizeTokenOrNamespace(InNamespace);
441 Если (IsCacheEnabled())
443   Если (const TObjectPtr<UNamingTokens>* Tokens = CachedNamingTokens.Find(SanitizedNamespace))
445     Если ((*Tokens) == nullptr)
448       Вызывает CachedNamingTokens.Remove(SanitizedNamespace)
449       Возвращает nullptr
452     Если (!bNativeOnly)
454       Возвращает *Tokens
457     Если (bNativeOnly && (*Tokens)->GetClass()->IsNative())
459       Возвращает *Tokens
464 Возвращает nullptr
```

<a id="sym-151370"></a>

## FNamingTokensEvaluationData::FNamingTokensEvaluationData

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEvaluationData.cpp, строка 7 · function

```
FNamingTokensEvaluationData::FNamingTokensEvaluationData()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-151371"></a>

## FNamingTokensEvaluationData::Initialize

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensEvaluationData.cpp, строка 11 · function

```
void FNamingTokensEvaluationData::Initialize()
```

AST · строки 11–14

```
13 Записывает в CurrentDateTime значение FDateTime::Now()
```

<a id="sym-151372"></a>

## DEFINE_LOG_CATEGORY

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogNamingTokens)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-151373"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNamingTokens,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-151374"></a>

## FNamingTokensModule::StartupModule

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensModule.cpp, строка 13 · function

```
void FNamingTokensModule::StartupModule()
```

AST · строки 13–16

```
15 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FNamingTokensModule::OnPostEngineInit)
```

<a id="sym-151375"></a>

## FNamingTokensModule::ShutdownModule

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensModule.cpp, строка 18 · function

```
void FNamingTokensModule::ShutdownModule()
```

AST · строки 18–29

```
20 Если (GEngine)
22   Если (UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>())
24     Вызывает NamingTokensSubsystem->UnregisterGlobalNamespace(UGlobalNamingTokens::GetGlobalNamespace())
28 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
```

<a id="sym-151376"></a>

## FNamingTokensModule::OnPostEngineInit

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensModule.cpp, строка 31 · function

```
void FNamingTokensModule::OnPostEngineInit()
```

AST · строки 31–43

```
33 Если (GEngine)
35   Если (UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>())
37     Если (!NamingTokensSubsystem->IsGlobalNamespaceRegistered(UGlobalNamingTokens::GetGlobalNamespace()))
39       Вызывает NamingTokensSubsystem->RegisterGlobalNamespace(UGlobalNamingTokens::GetGlobalNamespace())
```

<a id="sym-151377"></a>

## FNamingTokensModule::StartupModule

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensModule.h, строка 11 · prototype

```
void FNamingTokensModule::StartupModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151374)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-151378"></a>

## FNamingTokensModule::ShutdownModule

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensModule.h, строка 12 · prototype

```
void FNamingTokensModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151375)

<a id="sym-151379"></a>

## FNamingTokensModule::OnPostEngineInit

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/NamingTokensModule.h, строка 15 · prototype

```
void FNamingTokensModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0152.md#sym-151376)

<a id="sym-151380"></a>

## UE::NamingTokens::Utils::GetProcessTokenFunctionSignature

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtils.cpp, строка 11 · function

```
UFunction * UE::NamingTokens::Utils::GetProcessTokenFunctionSignature()
```

Границы Ctags · строки 11–16

```
13 Объявляет — UFunction* FunctionSignature = UNamingTokens::StaticClass()->FindFunctionByName(UNamingTokens::GetProcessTokenTemplateFunctionName());
14 Вызывает check(FunctionSignature)
15 Возвращает FunctionSignature
```

<a id="sym-151381"></a>

## UE::NamingTokens::Utils::ValidateTokenFunction

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtils.cpp, строка 18 · function

```
bool UE::NamingTokens::Utils::ValidateTokenFunction(const UFunction * InFunction)
```

Границы Ctags · строки 18–27

```
20 Вызывает check(InFunction)
21 Объявляет — const UFunction* FunctionSignature = GetProcessTokenFunctionSignature();
22 Возвращает InFunction->IsSignatureCompatibleWith(FunctionSignature, /* Ignore CPF_ReturnParm for inconsistency between native and BP return params. */ UFunction::GetDefaultIgnoredSignatureCompatibilityFlags() | CPF_ReturnParm) && InFunction->HasAnyFunctionFlags(FUNC_BlueprintCallable) && !InFunction->HasAnyFunctionFlags(FUNC_Private)
```

<a id="sym-151382"></a>

## UE::NamingTokens::Utils::CreateFormattedToken

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtils.cpp, строка 29 · function

```
FString UE::NamingTokens::Utils::CreateFormattedToken(const FNamingTokenData & InToken)
```

Границы Ctags · строки 29–32

```
31 Возвращает FString::Printf(TEXT("{%s}"), *InToken.TokenKey)
```

<a id="sym-151383"></a>

## UE::NamingTokens::Utils::GetNamespaceDelimiter

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtils.cpp, строка 34 · function

```
FString UE::NamingTokens::Utils::GetNamespaceDelimiter()
```

Границы Ctags · строки 34–39

```
36 Объявляет — static const FString Delimiter(TEXT(":"));
38 Возвращает Delimiter
```

<a id="sym-151384"></a>

## UE::NamingTokens::Utils::GetTokenKeysFromString

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtils.cpp, строка 41 · function

```
TArray<FString> UE::NamingTokens::Utils::GetTokenKeysFromString(const FString & InTokenString,bool bNormalizeString)
```

Границы Ctags · строки 41–58

```
43 Объявляет — const FString NormalizedString = bNormalizeString ? Private::NormalizeTokenString(InTokenString) : InTokenString;
44 Объявляет — static const FString PatternString = Private::GetTokenPatternString();
45 Объявляет — static const FRegexPattern Pattern(PatternString);
47 Объявляет — TSet<FString, FLocKeySetFuncs> Tokens;
48 Объявляет — FRegexMatcher Matcher(Pattern, NormalizedString);
50 Цикл с условием — while (Matcher.FindNext())
52   Объявляет — FString Token = Matcher.GetCaptureGroup(1);
53   Вызывает Token.RemoveSpacesInline()
54   Вызывает Tokens.Add(Token)
57 Возвращает Tokens.Array()
```

<a id="sym-151385"></a>

## UE::NamingTokens::Utils::IsTokenInString

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtils.cpp, строка 60 · function

```
bool UE::NamingTokens::Utils::IsTokenInString(const FString & InTokenKey,const FString & InTokenString)
```

Границы Ctags · строки 60–78

```
62 Объявляет — static const FString PatternString = Private::GetTokenPatternString();
63 Объявляет — static const FRegexPattern Pattern(PatternString);
65 Объявляет — FRegexMatcher Matcher(Pattern, InTokenString);
67 Цикл с условием — while (Matcher.FindNext())
69   Объявляет — const FString Token = Matcher.GetCaptureGroup(1);
70   Объявляет — const FString TokenNoNamespace = RemoveNamespaceFromTokenKey(Token);
71   Если (TokenNoNamespace.Equals(InTokenKey))
73     Возвращает true
77 Возвращает false
```

<a id="sym-151386"></a>

## UE::NamingTokens::Utils::GetNamespaceFromTokenKey

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtils.cpp, строка 80 · function

```
FString UE::NamingTokens::Utils::GetNamespaceFromTokenKey(const FString & InTokenKey)
```

Границы Ctags · строки 80–86

```
82 Объявляет — FString LeftPart, RightPart;
83 Вызывает InTokenKey.Split(GetNamespaceDelimiter(), &LeftPart, &RightPart)
85 Возвращает LeftPart
```

<a id="sym-151387"></a>

## UE::NamingTokens::Utils::RemoveNamespaceFromTokenKey

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtils.cpp, строка 88 · function

```
FString UE::NamingTokens::Utils::RemoveNamespaceFromTokenKey(const FString & InTokenKey)
```

Границы Ctags · строки 88–97

```
90 Объявляет — FString Result = InTokenKey;
91 Объявляет — FString LeftPart, RightPart;
92 Если (InTokenKey.Split(GetNamespaceDelimiter(), &LeftPart, &RightPart))
94   Записывает в Result значение RightPart
96 Возвращает Result
```

<a id="sym-151388"></a>

## UE::NamingTokens::Utils::CombineNamespaceAndTokenKey

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtils.cpp, строка 99 · function

```
FString UE::NamingTokens::Utils::CombineNamespaceAndTokenKey(const FString & InNamespace,const FString & InTokenKey)
```

Границы Ctags · строки 99–107

```
101 Если (InNamespace.IsEmpty())
103   Возвращает InTokenKey
106 Возвращает FString::Printf(TEXT("%s%s%s"), *InNamespace, *GetNamespaceDelimiter(), *InTokenKey)
```

<a id="sym-151389"></a>

## UE::NamingTokens::Utils::ValidateName

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtils.cpp, строка 109 · function

```
bool UE::NamingTokens::Utils::ValidateName(const FString & InName,FText & OutErrorMessage)
```

Границы Ctags · строки 109–142

```
111 Записывает в OutErrorMessage значение FText::GetEmpty()
113 Если (InName.IsEmpty())
115   Записывает в OutErrorMessage значение NSLOCTEXT("NamingTokenUtils", "StringEmpty", "String is empty")
117 Иначе
119   Объявляет — TSet<TCHAR> UniqueInvalidChars;
120   Перебор — for (const TCHAR& Char : InName)
124     Если (!FChar::IsAlpha(Char) && !FChar::IsDigit(Char) && Char != TEXT('_'))
126       Вызывает UniqueInvalidChars.Add(Char)
130   Если (UniqueInvalidChars.Num() > 0)
132     Объявляет — TArray<FString> InvalidStrings;
133     Перебор — for (const TCHAR& Char : UniqueInvalidChars)
135       Вызывает InvalidStrings.Add(FString::Printf(TEXT("'%c'"), Char))
137     Записывает в OutErrorMessage значение FText::FromString(TEXT("Invalid characters: ") + FString::Join(InvalidStrings, TEXT(", ")))
141 Возвращает OutErrorMessage.IsEmpty()
```

<a id="sym-151390"></a>

## UE::NamingTokens::Utils::Private::ForEachNamingTokensBlueprint

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtilsPrivate.cpp, строка 14 · function

```
void UE::NamingTokens::Utils::Private::ForEachNamingTokensBlueprint(const TFunction<void (const FAssetData & AssetData,const FTopLevelAssetPath & ClassObjectPath)> & Function)
```

Границы Ctags · строки 14–46

```
17 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
18 Объявляет — const IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
20 Объявляет — FARFilter Filter;
21 Вызывает Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
22 Записывает в Filter.bRecursiveClasses значение true
23 Записывает в Filter.bRecursivePaths значение true
25 Объявляет — TArray<FAssetData> BlueprintAssets;
26 Вызывает AssetRegistry.GetAssets(Filter, BlueprintAssets)
28 Объявляет — TSet<FTopLevelAssetPath> DerivedClassNames;
29 Вызывает AssetRegistry.GetDerivedClassNames({ UNamingTokens::StaticClass()->GetClassPathName() }, {}, DerivedClassNames)
31 Перебор — for (const FAssetData& NamingTokenAssetData : BlueprintAssets)
34   Объявляет — const FAssetDataTagMapSharedView::FFindTagResult Result = NamingTokenAssetData.TagsAndValues.FindTag(TEXT("GeneratedClass"));
35   Если (Result.IsSet())
37     Объявляет — const FString& GeneratedClassPathPtr = Result.GetValue();
38     Объявляет — const FTopLevelAssetPath ClassObjectPath(FPackageName::ExportTextPathToObjectPath(*GeneratedClassPathPtr));
40     Если (DerivedClassNames.Contains(ClassObjectPath))
42       Вызывает Function(NamingTokenAssetData, ClassObjectPath)
```

<a id="sym-151391"></a>

## UE::NamingTokens::Utils::Private::NormalizeTokenString

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtilsPrivate.cpp, строка 48 · function

```
FString UE::NamingTokens::Utils::Private::NormalizeTokenString(const FString & InTokenString)
```

Границы Ctags · строки 48–76

```
50 Объявляет — const FRegexPattern Pattern(TEXT(R"(\{([^}]*)\})"));
51 Объявляет — FRegexMatcher Matcher(Pattern, InTokenString);
53 Объявляет — FString Output;
54 Объявляет — int32 LastIndex = 0;
56 Цикл с условием — while (Matcher.FindNext())
58   Объявляет — const int32 Start = Matcher.GetMatchBeginning();
59   Объявляет — const int32 End = Matcher.GetMatchEnding();
61   Обновляет Output операцией += с InTokenString.Mid(LastIndex, Start - LastIndex)
63   Объявляет — FString Inner = Matcher.GetCaptureGroup(1);
64   Вызывает Inner.ReplaceInline(TEXT(" "), TEXT(""))
65   Вызывает Inner.ReplaceInline(TEXT("\t"), TEXT(""))
66   Вызывает Inner.ReplaceInline(TEXT("\n"), TEXT(""))
67   Вызывает Inner.ReplaceInline(TEXT("\r"), TEXT(""))
69   Обновляет Output операцией += с FString::Printf(TEXT("{%s}"), *Inner)
71   Записывает в LastIndex значение End
74 Обновляет Output операцией += с InTokenString.Mid(LastIndex)
75 Возвращает Output
```

<a id="sym-151392"></a>

## UE::NamingTokens::Utils::Private::SanitizeTokenOrNamespace

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtilsPrivate.cpp, строка 78 · function

```
FString UE::NamingTokens::Utils::Private::SanitizeTokenOrNamespace(const FString & InString)
```

Границы Ctags · строки 78–84

```
80 Объявляет — FString SanitizedString = InString;
81 Вызывает SanitizedString.RemoveSpacesInline()
83 Возвращает SanitizedString
```

<a id="sym-151393"></a>

## UE::NamingTokens::Utils::Private::GetTokenPatternString

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtilsPrivate.cpp, строка 86 · function

```
FString UE::NamingTokens::Utils::Private::GetTokenPatternString()
```

Границы Ctags · строки 86–89

```
88 Возвращает FString::Printf(TEXT(R"(\{\s*((?:[a-zA-Z0-9_]+%s)*[a-zA-Z0-9_]+)\s*\})"), *GetNamespaceDelimiter())
```

<a id="sym-151394"></a>

## UE::NamingTokens::Utils::Private::ForEachNamingTokensBlueprint

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtilsPrivate.h, строка 13 · prototype

```
void UE::NamingTokens::Utils::Private::ForEachNamingTokensBlueprint(const TFunction<void (const FAssetData & AssetData,const FTopLevelAssetPath & ClassObjectPath)> & Function)
```

[Разбор связанной реализации](symbols-0152.md#sym-151390)

Комментарий исходника

```
Iterate each Naming Tokens blueprint asset, executing a function for each qualifying asset.
```

<a id="sym-151395"></a>

## UE::NamingTokens::Utils::Private::NormalizeTokenString

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtilsPrivate.h, строка 16 · prototype

```
FString UE::NamingTokens::Utils::Private::NormalizeTokenString(const FString & InTokenString)
```

[Разбор связанной реализации](symbols-0152.md#sym-151391)

Комментарий исходника

```
Preprocess a string removing any spaces within braces.
```

<a id="sym-151396"></a>

## UE::NamingTokens::Utils::Private::SanitizeTokenOrNamespace

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtilsPrivate.h, строка 19 · prototype

```
FString UE::NamingTokens::Utils::Private::SanitizeTokenOrNamespace(const FString & InString)
```

[Разбор связанной реализации](symbols-0152.md#sym-151392)

Комментарий исходника

```
Remove spaces from within tokens or namespaces.
```

<a id="sym-151397"></a>

## UE::NamingTokens::Utils::Private::GetTokenPatternString

Plugins/Developer/NamingTokens/Source/NamingTokens/Private/Utils/NamingTokenUtilsPrivate.h, строка 22 · prototype

```
FString UE::NamingTokens::Utils::Private::GetTokenPatternString()
```

[Разбор связанной реализации](symbols-0152.md#sym-151393)

Комментарий исходника

```
Retrieve the token regex.
```

<a id="sym-151398"></a>

## UGlobalNamingTokens::UGlobalNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/GlobalNamingTokens.h, строка 20 · prototype

```
UE_API UGlobalNamingTokens::UGlobalNamingTokens()
```

[Разбор связанной реализации](symbols-0152.md#sym-151286)

<a id="sym-151399"></a>

## UGlobalNamingTokens::GetGlobalNamespace

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/GlobalNamingTokens.h, строка 22 · function

```
const FString & UGlobalNamingTokens::GetGlobalNamespace()
```

Границы Ctags · строки 22–22

```
22 Возвращает GlobalNamespace
```

<a id="sym-151400"></a>

## UGlobalNamingTokens::OnCreateDefaultTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/GlobalNamingTokens.h, строка 26 · prototype

```
UE_API void UGlobalNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

[Разбор связанной реализации](symbols-0152.md#sym-151287)

Комментарий исходника

```
Define any default tokens.
```

<a id="sym-151401"></a>

## INamingTokensModule::Get

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/INamingTokensModule.h, строка 15 · function

```
INamingTokensModule & INamingTokensModule::Get()
```

Границы Ctags · строки 15–18

```
17 Возвращает FModuleManager::LoadModuleChecked<INamingTokensModule>("NamingTokens")
```

<a id="sym-151402"></a>

## INamingTokensModule::IsAvailable

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/INamingTokensModule.h, строка 25 · function

```
bool INamingTokensModule::IsAvailable()
```

AST · строки 25–25

```
25 Возвращает FModuleManager::Get().IsModuleLoaded("NamingTokens")
```

<a id="sym-151403"></a>

## FNamingTokenData::FNamingTokenData

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokenData.h, строка 56 · prototype

```
FNamingTokenData::FNamingTokenData()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-151404"></a>

## FNamingTokenData::DECLARE_DELEGATE_RetVal

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokenData.h, строка 58 · prototype

```
FNamingTokenData::DECLARE_DELEGATE_RetVal(FText,FTokenProcessorDelegateNative)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FTokenProcessorDelegateNative). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-151405"></a>

## FNamingTokenData::FNamingTokenData

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokenData.h, строка 60 · prototype

```
UE_API FNamingTokenData::FNamingTokenData(const FString & InTokenKey)
```

[Разбор связанной реализации](symbols-0152.md#sym-151308)

<a id="sym-151406"></a>

## FNamingTokenData::FNamingTokenData

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokenData.h, строка 61 · prototype

```
UE_API FNamingTokenData::FNamingTokenData(const FString & InTokenKey,const FText & InTokenDisplayName,const FTokenProcessorDelegateNative & InTokenProcessor)
```

[Разбор связанной реализации](symbols-0152.md#sym-151309)

<a id="sym-151407"></a>

## FNamingTokenData::FNamingTokenData

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokenData.h, строка 62 · prototype

```
UE_API FNamingTokenData::FNamingTokenData(const FString & InTokenKey,const FText & InTokenDisplayName,const FText & InTokenDescription,const FTokenProcessorDelegateNative & InTokenProcessor)
```

[Разбор связанной реализации](symbols-0152.md#sym-151310)

<a id="sym-151408"></a>

## FNamingTokenData::operator ==

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokenData.h, строка 89 · prototype

```
UE_API bool FNamingTokenData::operator ==(const FNamingTokenData & Other) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151312)

<a id="sym-151409"></a>

## FNamingTokenData::Equals

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokenData.h, строка 92 · prototype

```
UE_API bool FNamingTokenData::Equals(const FNamingTokenData & Other,bool bCaseSensitive=true) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151311)

Комментарий исходника

```
Checks for equality dependent on case sensitivity.
```

<a id="sym-151410"></a>

## GetTypeHash

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokenData.h, строка 94 · function

```
uint32 GetTypeHash(const FNamingTokenData & Item)
```

AST · строки 94–98

```
96 Объявляет — const uint32 Hash = FCrc::StrCrc32(*Item.TokenKey);
97 Возвращает Hash
```

<a id="sym-151411"></a>

## UNamingTokens::UNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 22 · prototype

```
UE_API UNamingTokens::UNamingTokens()
```

[Разбор связанной реализации](symbols-0152.md#sym-151313)

<a id="sym-151412"></a>

## UNamingTokens::PostInitProperties

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 24 · prototype

```
UE_API void UNamingTokens::PostInitProperties()
```

[Разбор связанной реализации](symbols-0152.md#sym-151314)

<a id="sym-151413"></a>

## UNamingTokens::GetWorld

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 25 · prototype

```
UE_API UWorld * UNamingTokens::GetWorld() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151315)

<a id="sym-151414"></a>

## UNamingTokens::Validate

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 28 · prototype

```
UE_API void UNamingTokens::Validate() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151316)

Комментарий исходника

```
Validate internal values including namespace and token keys.
```

<a id="sym-151415"></a>

## UNamingTokens::CreateDefaultTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 31 · prototype

```
UE_API void UNamingTokens::CreateDefaultTokens()
```

[Разбор связанной реализации](symbols-0152.md#sym-151317)

Комментарий исходника

```
Create any default tokens.
```

<a id="sym-151416"></a>

## UNamingTokens::PostEditChangeProperty

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 34 · prototype

```
UE_API void UNamingTokens::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0152.md#sym-151318)

<a id="sym-151417"></a>

## UNamingTokens::EvaluateTestToken

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 36 · prototype

```
UE_API void UNamingTokens::EvaluateTestToken()
```

[Разбор связанной реализации](symbols-0152.md#sym-151319)

Комментарий исходника

```
Evaluate the test token input.
```

<a id="sym-151418"></a>

## UNamingTokens::OnCreateDefaultTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 41 · prototype

```
UE_API void UNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

[Разбор связанной реализации](symbols-0152.md#sym-151320)

Комментарий исходника

```
Define any default tokens.
```

<a id="sym-151419"></a>

## UNamingTokens::EvaluateTokenText

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 45 · prototype

```
UE_API FNamingTokenResultData UNamingTokens::EvaluateTokenText(const FText & InTokenText,const TArray<UObject * > & InContexts={})
```

[Разбор связанной реализации](symbols-0152.md#sym-151321)

Комментарий исходника

```
Evaluate token text. Creates EvaluationData.
```

<a id="sym-151420"></a>

## UNamingTokens::EvaluateTokenText

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 48 · prototype

```
UE_API FNamingTokenResultData UNamingTokens::EvaluateTokenText(const FText & InTokenText,const FNamingTokensEvaluationData & InEvaluationData)
```

[Разбор связанной реализации](symbols-0152.md#sym-151322)

Комментарий исходника

```
Evaluate token text for a given EvaluationData.
```

<a id="sym-151421"></a>

## UNamingTokens::GetFormattedTokensStringForDisplay

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 51 · prototype

```
UE_API FString UNamingTokens::GetFormattedTokensStringForDisplay() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151326)

Комментарий исходника

```
Creates a friendly display string of all tokens.
```

<a id="sym-151422"></a>

## UNamingTokens::GetDefaultTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 54 · prototype

```
UE_API const TArray<FNamingTokenData> & UNamingTokens::GetDefaultTokens() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151327)

Комментарий исходника

```
Retrieve the default tokens.
```

<a id="sym-151423"></a>

## UNamingTokens::GetCustomTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 57 · prototype

```
UE_API const TArray<FNamingTokenData> & UNamingTokens::GetCustomTokens() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151328)

Комментарий исходника

```
Retrieve the custom tokens.
```

<a id="sym-151424"></a>

## UNamingTokens::RegisterExternalTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 67 · prototype

```
UE_API TArray<FNamingTokenData> & UNamingTokens::RegisterExternalTokens(FGuid & OutGuid)
```

[Разбор связанной реализации](symbols-0152.md#sym-151329)

Комментарий исходника

```
Register an external token array which is managed from a caller. This is transient data.
To retrieve the array, call GetExternalTokensChecked and pass in the Guid.

@param OutGuid The new guid these tokens are registered under.

@return A reference to the token array. This reference may be invalidated if another array is registered.
```

<a id="sym-151425"></a>

## UNamingTokens::UnregisterExternalTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 74 · prototype

```
UE_API void UNamingTokens::UnregisterExternalTokens(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0152.md#sym-151330)

Комментарий исходника

```
Unregister and clear out external tokens.

@param InGuid The guid to unregister.
```

<a id="sym-151426"></a>

## UNamingTokens::AreExternalTokensRegistered

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 82 · prototype

```
UE_API bool UNamingTokens::AreExternalTokensRegistered(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151331)

Комментарий исходника

```
Check if external tokens are registered for a guid.

@param InGuid The guid which was registered for these external tokens.
@return True if the tokens are registered, false if they are not registered.
```

<a id="sym-151427"></a>

## UNamingTokens::GetExternalTokensChecked

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 90 · prototype

```
UE_API TArray<FNamingTokenData> & UNamingTokens::GetExternalTokensChecked(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0152.md#sym-151332)

Комментарий исходника

```
Retrieve the external tokens. Tokens must be registered and exist.

@param InGuid The guid which was registered for these external tokens.
@return A reference to the token array. This reference may be invalidated if another array is registered.
```

<a id="sym-151428"></a>

## UNamingTokens::GetAllTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 93 · prototype

```
UE_API TArray<FNamingTokenData> UNamingTokens::GetAllTokens() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151333)

Комментарий исходника

```
Retrieve all tokens.
```

<a id="sym-151429"></a>

## UNamingTokens::GetNamespace

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 96 · function

```
const FString & UNamingTokens::GetNamespace() const
```

Границы Ctags · строки 96–96

```
96 Возвращает Namespace
```

<a id="sym-151430"></a>

## UNamingTokens::GetNamespacePropertyName

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 98 · function

```
FName UNamingTokens::GetNamespacePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNamingTokens, Namespace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает GET_MEMBER_NAME_CHECKED(UNamingTokens, Namespace)
```

<a id="sym-151431"></a>

## UNamingTokens::GetIsPrivateNamespacePropertyName

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 100 · function

```
FName UNamingTokens::GetIsPrivateNamespacePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UNamingTokens, bIsPrivateNamespace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает GET_MEMBER_NAME_CHECKED(UNamingTokens, bIsPrivateNamespace)
```

<a id="sym-151432"></a>

## UNamingTokens::GetNamespaceDisplayName

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 103 · function

```
const FText & UNamingTokens::GetNamespaceDisplayName() const
```

Границы Ctags · строки 103–103

```
103 Возвращает NamespaceDisplayName
```

<a id="sym-151433"></a>

## UNamingTokens::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 106 · prototype

```
UNamingTokens::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPreEvaluate,const FNamingTokensEvaluationData & InEvaluationData)
```

Явное объявление · строки 106–106

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreEvaluate,const FNamingTokensEvaluationData & InEvaluationData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-151434"></a>

## UNamingTokens::GetOnPreEvaluateEvent

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 107 · function

```
FOnPreEvaluate & UNamingTokens::GetOnPreEvaluateEvent()
```

Границы Ctags · строки 107–107

```
107 Возвращает OnPreEvaluateEvent
```

<a id="sym-151435"></a>

## UNamingTokens::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 109 · prototype

```
UNamingTokens::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPostEvaluate,const FNamingTokenResultData & InResultData)
```

Явное объявление · строки 109–109

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostEvaluate,const FNamingTokenResultData & InResultData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-151436"></a>

## UNamingTokens::GetOnPostEvaluateEvent

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 110 · function

```
FOnPostEvaluate & UNamingTokens::GetOnPostEvaluateEvent()
```

Границы Ctags · строки 110–110

```
110 Возвращает OnPostEvaluateEvent
```

<a id="sym-151437"></a>

## UNamingTokens::GetCurrentDateTime

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 114 · prototype

```
UE_API FDateTime UNamingTokens::GetCurrentDateTime() const
```

Явное объявление · строки 114–114

```
114 Событие UNamingTokens::GetCurrentDateTime допускает переопределение в Blueprint. Нативная точка реализации — GetCurrentDateTime_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0152.md#sym-151335)

<a id="sym-151438"></a>

## UNamingTokens::IsPrivateNamespace

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 118 · prototype

```
UE_API bool UNamingTokens::IsPrivateNamespace() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151334)

Комментарий исходника

```
If this namespace is private.
```

<a id="sym-151439"></a>

## UNamingTokens::GetCurrentDateTime_Implementation

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 121 · prototype

```
UE_API FDateTime UNamingTokens::GetCurrentDateTime_Implementation() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151335)

<a id="sym-151440"></a>

## UNamingTokens::GetProcessTokenTemplateFunctionName

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 124 · function

```
FName UNamingTokens::GetProcessTokenTemplateFunctionName()
```

Возвращает результат GET_FUNCTION_NAME_CHECKED с аргументами UNamingTokens, ProcessTokenTemplateFunction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает GET_FUNCTION_NAME_CHECKED(UNamingTokens, ProcessTokenTemplateFunction)
```

<a id="sym-151441"></a>

## UNamingTokens::GetOnPreEvaluateFunctionName

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 126 · function

```
FName UNamingTokens::GetOnPreEvaluateFunctionName()
```

Возвращает результат GET_FUNCTION_NAME_CHECKED с аргументами UNamingTokens, OnPreEvaluate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает GET_FUNCTION_NAME_CHECKED(UNamingTokens, OnPreEvaluate)
```

<a id="sym-151442"></a>

## UNamingTokens::GetOnPostEvaluateFunctionName

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 127 · function

```
FName UNamingTokens::GetOnPostEvaluateFunctionName()
```

Возвращает результат GET_FUNCTION_NAME_CHECKED с аргументами UNamingTokens, OnPostEvaluate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает GET_FUNCTION_NAME_CHECKED(UNamingTokens, OnPostEvaluate)
```

<a id="sym-151443"></a>

## UNamingTokens::ProcessTokenTemplateFunction

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 132 · function

```
FText UNamingTokens::ProcessTokenTemplateFunction()
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает FText::GetEmpty()
```

<a id="sym-151444"></a>

## UNamingTokens::PreEvaluate

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 140 · prototype

```
UE_API void UNamingTokens::PreEvaluate(const FNamingTokensEvaluationData & InEvaluationData)
```

[Разбор связанной реализации](symbols-0152.md#sym-151336)

Комментарий исходника

```
Called prior to token evaluation.

@param InEvaluationData Shared information across namespaces.
```

<a id="sym-151445"></a>

## UNamingTokens::PostEvaluate

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 145 · prototype

```
UE_API void UNamingTokens::PostEvaluate(const FNamingTokenResultData & InResultData)
```

[Разбор связанной реализации](symbols-0152.md#sym-151337)

Комментарий исходника

```
Called after all tokens have evaluated.
```

<a id="sym-151446"></a>

## UNamingTokens::OnPreEvaluate

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 156 · prototype

```
UE_API void UNamingTokens::OnPreEvaluate(const FNamingTokensEvaluationData & InEvaluationData)
```

Явное объявление · строки 156–156

```
156 Событие UNamingTokens::OnPreEvaluate допускает переопределение в Blueprint. Нативная точка реализации — OnPreEvaluate_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0152.md#sym-151338)

<a id="sym-151447"></a>

## UNamingTokens::OnPreEvaluate_Implementation

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 157 · prototype

```
UE_API void UNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

[Разбор связанной реализации](symbols-0152.md#sym-151338)

<a id="sym-151448"></a>

## UNamingTokens::OnPostEvaluate

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 161 · prototype

```
UE_API void UNamingTokens::OnPostEvaluate()
```

Явное объявление · строки 161–161

```
161 Событие UNamingTokens::OnPostEvaluate допускает переопределение в Blueprint. Нативная точка реализации — OnPostEvaluate_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0152.md#sym-151339)

<a id="sym-151449"></a>

## UNamingTokens::OnPostEvaluate_Implementation

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 162 · prototype

```
UE_API void UNamingTokens::OnPostEvaluate_Implementation()
```

[Разбор связанной реализации](symbols-0152.md#sym-151339)

<a id="sym-151450"></a>

## UNamingTokens::ProcessToken

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 171 · prototype

```
UE_API FText UNamingTokens::ProcessToken(const FNamingTokenData & InToken,const FString & InUserProvidedNamespace,const FString & InUserTokenString,FText & InOutFormattedText)
```

[Разбор связанной реализации](symbols-0152.md#sym-151340)

Комментарий исходника

```
Process a token if is defined and return evaluated text.
```

<a id="sym-151451"></a>

## UNamingTokens::FindBlueprintFunctionForToken

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokens.h, строка 174 · prototype

```
UE_API UFunction * UNamingTokens::FindBlueprintFunctionForToken(const FNamingTokenData & InTokenData) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151341)

Комментарий исходника

```
Return a blueprint function for a token processor if it exists.
```

<a id="sym-151452"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 15 · prototype

```
DECLARE_DELEGATE_OneParam(FFilterNamespace,TSet<FString> &)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FFilterNamespace,TSet<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-151453"></a>

## UNamingTokensEngineSubsystem::UNamingTokensEngineSubsystem

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 58 · prototype

```
UE_API UNamingTokensEngineSubsystem::UNamingTokensEngineSubsystem()
```

[Разбор связанной реализации](symbols-0152.md#sym-151344)

<a id="sym-151454"></a>

## UNamingTokensEngineSubsystem::GetNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 69 · prototype

```
UE_API UNamingTokens * UNamingTokensEngineSubsystem::GetNamingTokens(const FString & InNamespace) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151345)

Комментарий исходника

```
Lookup naming tokens given a namespace. This will look first in cached naming tokens,
then native classes, then blueprint classes. Call ClearCachedNamingTokens to reset the cache
and force a full lookup.

@param InNamespace The namespace of the tokens.
@return The found Naming Tokens object, or nullptr.
```

<a id="sym-151455"></a>

## UNamingTokensEngineSubsystem::GetNamingTokensNative

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 80 · prototype

```
UE_API UNamingTokens * UNamingTokensEngineSubsystem::GetNamingTokensNative(const FString & InNamespace) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151348)

Комментарий исходника

```
Lookup naming tokens given a namespace. This will look first in cached naming tokens,
then native classes. Call ClearCachedNamingTokens to reset the cache
and force a full lookup.

@param InNamespace The namespace of the tokens.
@return The found Naming Tokens object, or nullptr.
```

<a id="sym-151456"></a>

## UNamingTokensEngineSubsystem::GetMultipleNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 89 · prototype

```
UE_API TArray<UNamingTokens * > UNamingTokensEngineSubsystem::GetMultipleNamingTokens(const TArray<FString> & InNamespaces) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151349)

Комментарий исходника

```
Lookup multiple naming tokens from multiple namespaces.

@param InNamespaces An array of all token namespaces.
@return An array of matching tokens objects.
```

<a id="sym-151457"></a>

## UNamingTokensEngineSubsystem::EvaluateTokenText

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 101 · prototype

```
UE_API FNamingTokenResultData UNamingTokensEngineSubsystem::EvaluateTokenText(const FText & InTokenText,const FNamingTokenFilterArgs & InFilter,const TArray<UObject * > & InContexts)
```

[Разбор связанной реализации](symbols-0152.md#sym-151350)

Комментарий исходника

```
Parse and evaluate token text.

@param InTokenText The text containing unprocessed tokens.
@param InFilter [Optional] Filter to determine which namespaces to use.
@param InContexts [Optional] Context objects to pass to naming tokens.

@return The result of the evaluation.
```

<a id="sym-151458"></a>

## UNamingTokensEngineSubsystem::EvaluateTokenText

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 102 · prototype

```
UE_API FNamingTokenResultData UNamingTokensEngineSubsystem::EvaluateTokenText(const FText & InTokenText,const FNamingTokenFilterArgs & InFilter=FNamingTokenFilterArgs ())
```

[Разбор связанной реализации](symbols-0152.md#sym-151351)

<a id="sym-151459"></a>

## UNamingTokensEngineSubsystem::EvaluateTokenString

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 114 · prototype

```
UE_API FNamingTokenResultData UNamingTokensEngineSubsystem::EvaluateTokenString(const FString & InTokenString,const FNamingTokenFilterArgs & InFilter,const TArray<UObject * > & InContexts)
```

[Разбор связанной реализации](symbols-0152.md#sym-151352)

Комментарий исходника

```
Parse and evaluate token string.

@param InTokenString The string containing unprocessed tokens.
@param InFilter [Optional] Filter to determine which namespaces to use.
@param InContexts [Optional] Context objects to pass to naming tokens.

@return The result of the evaluation.
```

<a id="sym-151460"></a>

## UNamingTokensEngineSubsystem::EvaluateTokenString

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 115 · prototype

```
UE_API FNamingTokenResultData UNamingTokensEngineSubsystem::EvaluateTokenString(const FString & InTokenString,const FNamingTokenFilterArgs & InFilter=FNamingTokenFilterArgs ())
```

[Разбор связанной реализации](symbols-0152.md#sym-151353)

<a id="sym-151461"></a>

## UNamingTokensEngineSubsystem::EvaluateTokenList

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 127 · prototype

```
UE_API TArray<FNamingTokenValueData> UNamingTokensEngineSubsystem::EvaluateTokenList(const TArray<FString> & InTokenList,const FNamingTokenFilterArgs & InFilter,const TArray<UObject * > & InContexts)
```

[Разбор связанной реализации](symbols-0152.md#sym-151354)

Комментарий исходника

```
Given a list of tokens, return a list of all found tokens and their values.

@param InTokenList A list of raw tokens. Tokens can include their namespace, but do not include brackets.
@param InFilter [Optional] Filter to determine which namespaces to use.
@param InContexts [Optional] Context objects to pass to naming tokens.

@return Evaluation data for each token.
```

<a id="sym-151462"></a>

## UNamingTokensEngineSubsystem::EvaluateTokenList

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 128 · prototype

```
UE_API TArray<FNamingTokenValueData> UNamingTokensEngineSubsystem::EvaluateTokenList(const TArray<FString> & InTokenList,const FNamingTokenFilterArgs & InFilter=FNamingTokenFilterArgs ())
```

[Разбор связанной реализации](symbols-0152.md#sym-151356)

<a id="sym-151463"></a>

## UNamingTokensEngineSubsystem::RegisterGlobalNamespace

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 135 · prototype

```
UE_API void UNamingTokensEngineSubsystem::RegisterGlobalNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-0152.md#sym-151357)

Комментарий исходника

```
Register tokens as a global namespace. This prevents the need to include the namespace in a token string.
@param InNamespace The namespace of the tokens to register.
```

<a id="sym-151464"></a>

## UNamingTokensEngineSubsystem::UnregisterGlobalNamespace

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 142 · prototype

```
UE_API void UNamingTokensEngineSubsystem::UnregisterGlobalNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-0152.md#sym-151358)

Комментарий исходника

```
Remove tokens from a global namespace.
@param InNamespace The namespace of the tokens to unregister.
```

<a id="sym-151465"></a>

## UNamingTokensEngineSubsystem::IsGlobalNamespaceRegistered

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 146 · prototype

```
UE_API bool UNamingTokensEngineSubsystem::IsGlobalNamespaceRegistered(const FString & InNamespace) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151359)

Комментарий исходника

```
Checks if a namespace is registered globally.
```

<a id="sym-151466"></a>

## UNamingTokensEngineSubsystem::GetGlobalNamespaces

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 150 · prototype

```
UE_API TArray<FString> UNamingTokensEngineSubsystem::GetGlobalNamespaces() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151360)

Комментарий исходника

```
Retrieve the registered global namespaces.
```

<a id="sym-151467"></a>

## UNamingTokensEngineSubsystem::GetAllNamespaces

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 154 · prototype

```
UE_API TArray<FString> UNamingTokensEngineSubsystem::GetAllNamespaces(bool bIncludePrivateNamespaces=false) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151342)

Комментарий исходника

```
Retrieve all discovered namespaces.
```

<a id="sym-151468"></a>

## UNamingTokensEngineSubsystem::RegisterNamespaceFilter

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 157 · prototype

```
UE_API void UNamingTokensEngineSubsystem::RegisterNamespaceFilter(const FName OwnerName,FFilterNamespace Delegate)
```

[Разбор связанной реализации](symbols-0152.md#sym-151361)

Комментарий исходника

```
Register a delegate to filter the list of namespaces that can be used to evaluate tokens
```

<a id="sym-151469"></a>

## UNamingTokensEngineSubsystem::UnregisterNamespaceFilter

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 160 · prototype

```
UE_API void UNamingTokensEngineSubsystem::UnregisterNamespaceFilter(const FName OwnerName)
```

[Разбор связанной реализации](symbols-0152.md#sym-151362)

Комментарий исходника

```
Remove a delegate from the list of namespace filters
```

<a id="sym-151470"></a>

## UNamingTokensEngineSubsystem::GetNamingTokenNamespacesFromString

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 163 · prototype

```
UE_API TSet<FString> UNamingTokensEngineSubsystem::GetNamingTokenNamespacesFromString(const FString & InTokenString,const FNamingTokenFilterArgs & InFilter=FNamingTokenFilterArgs ()) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151363)

Комментарий исходника

```
Locate all reference naming token namespaces from a given string.
```

<a id="sym-151471"></a>

## UNamingTokensEngineSubsystem::GetFormattedTokensStringForDisplay

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 166 · prototype

```
UE_API FString UNamingTokensEngineSubsystem::GetFormattedTokensStringForDisplay(const FNamingTokenFilterArgs & InFilter) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151364)

Комментарий исходника

```
Creates a friendly display string of all tokens.
```

<a id="sym-151472"></a>

## UNamingTokensEngineSubsystem::ClearCachedNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 173 · prototype

```
UE_API void UNamingTokensEngineSubsystem::ClearCachedNamingTokens()
```

[Разбор связанной реализации](symbols-0152.md#sym-151365)

Комментарий исходника

```
Clears all currently cached naming tokens. They will be loaded on demand when required.
This can avoid an editor restart if a namespace is adjusted on a BP asset, and you don't want the old namespace to access it.
```

<a id="sym-151473"></a>

## UNamingTokensEngineSubsystem::IsCacheEnabled

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 176 · prototype

```
UE_API bool UNamingTokensEngineSubsystem::IsCacheEnabled() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151366)

Комментарий исходника

```
If the cache is currently enabled.
```

<a id="sym-151474"></a>

## UNamingTokensEngineSubsystem::SetCacheEnabled

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 179 · prototype

```
UE_API void UNamingTokensEngineSubsystem::SetCacheEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0152.md#sym-151367)

Комментарий исходника

```
Configure whether the cache is enabled or not.
```

<a id="sym-151475"></a>

## UNamingTokensEngineSubsystem::LoadNamingToken

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 187 · prototype

```
UNamingTokens * UNamingTokensEngineSubsystem::LoadNamingToken(const TSoftClassPtr<UNamingTokens> & InTokensClass,const FString & InNamespace) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151368)

<a id="sym-151476"></a>

## UNamingTokensEngineSubsystem::GetNamingTokenFromCache

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEngineSubsystem.h, строка 188 · prototype

```
UNamingTokens * UNamingTokensEngineSubsystem::GetNamingTokenFromCache(const FString & InNamespace,bool bNativeOnly=false) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151369)

<a id="sym-151477"></a>

## FNamingTokensEvaluationData::FNamingTokensEvaluationData

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEvaluationData.h, строка 19 · prototype

```
FNamingTokensEvaluationData::FNamingTokensEvaluationData()
```

[Разбор связанной реализации](symbols-0152.md#sym-151370)

<a id="sym-151478"></a>

## FNamingTokensEvaluationData::Initialize

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/NamingTokensEvaluationData.h, строка 22 · prototype

```
void FNamingTokensEvaluationData::Initialize()
```

[Разбор связанной реализации](symbols-0152.md#sym-151371)

Комментарий исходника

```
Initialize any constant data that isn't safe to do so in the ctor, like DateTime.
```

<a id="sym-151479"></a>

## UE::NamingTokens::Utils::GetProcessTokenFunctionSignature

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/Utils/NamingTokenUtils.h, строка 12 · prototype

```
UFunction * UE::NamingTokens::Utils::GetProcessTokenFunctionSignature()
```

[Разбор связанной реализации](symbols-0152.md#sym-151380)

Комментарий исходника

```
Return the signature function all blueprint token processing should use.
```

<a id="sym-151480"></a>

## UE::NamingTokens::Utils::ValidateTokenFunction

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/Utils/NamingTokenUtils.h, строка 15 · prototype

```
bool UE::NamingTokens::Utils::ValidateTokenFunction(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0152.md#sym-151381)

Комментарий исходника

```
Validate that a token function can be used for token processing.
```

<a id="sym-151481"></a>

## UE::NamingTokens::Utils::CreateFormattedToken

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/Utils/NamingTokenUtils.h, строка 18 · prototype

```
FString UE::NamingTokens::Utils::CreateFormattedToken(const FNamingTokenData & InToken)
```

[Разбор связанной реализации](symbols-0152.md#sym-151382)

Комментарий исходника

```
Formats a token key into {key}.
```

<a id="sym-151482"></a>

## UE::NamingTokens::Utils::GetNamespaceDelimiter

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/Utils/NamingTokenUtils.h, строка 21 · prototype

```
FString UE::NamingTokens::Utils::GetNamespaceDelimiter()
```

[Разбор связанной реализации](symbols-0152.md#sym-151383)

Комментарий исходника

```
Retrieve the delimiter for the namespace.
```

<a id="sym-151483"></a>

## UE::NamingTokens::Utils::GetTokenKeysFromString

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/Utils/NamingTokenUtils.h, строка 28 · prototype

```
TArray<FString> UE::NamingTokens::Utils::GetTokenKeysFromString(const FString & InTokenString,bool bNormalizeString=true)
```

[Разбор связанной реализации](symbols-0152.md#sym-151384)

Комментарий исходника

```
Extract all token keys from a string.
@param InTokenString The string to process.
@param bNormalizeString If the string should be normalized first, stripping any whitespace within braces.
```

<a id="sym-151484"></a>

## UE::NamingTokens::Utils::IsTokenInString

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/Utils/NamingTokenUtils.h, строка 31 · prototype

```
bool UE::NamingTokens::Utils::IsTokenInString(const FString & InTokenKey,const FString & InTokenString)
```

[Разбор связанной реализации](symbols-0152.md#sym-151385)

Комментарий исходника

```
Checks if a token is present in a string.
```

<a id="sym-151485"></a>

## UE::NamingTokens::Utils::GetNamespaceFromTokenKey

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/Utils/NamingTokenUtils.h, строка 38 · prototype

```
FString UE::NamingTokens::Utils::GetNamespaceFromTokenKey(const FString & InTokenKey)
```

[Разбор связанной реализации](symbols-0152.md#sym-151386)

Комментарий исходника

```
Return the namespace from a token key, or an empty string.
@param InTokenKey The token key shouldn't have any additional formatting beyond the namespace, eg "namespace:token"
@return The namespace, or an empty string.
```

<a id="sym-151486"></a>

## UE::NamingTokens::Utils::RemoveNamespaceFromTokenKey

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/Utils/NamingTokenUtils.h, строка 45 · prototype

```
FString UE::NamingTokens::Utils::RemoveNamespaceFromTokenKey(const FString & InTokenKey)
```

[Разбор связанной реализации](symbols-0152.md#sym-151387)

Комментарий исходника

```
Remove the namespace from the given token key.
@param InTokenKey The token key shouldn't have any additional formatting beyond the namespace, eg "namespace:token"
@return The token key without the namespace, or the InTokenKey if there was no namespace.
```

<a id="sym-151487"></a>

## UE::NamingTokens::Utils::CombineNamespaceAndTokenKey

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/Utils/NamingTokenUtils.h, строка 53 · prototype

```
FString UE::NamingTokens::Utils::CombineNamespaceAndTokenKey(const FString & InNamespace,const FString & InTokenKey)
```

[Разбор связанной реализации](symbols-0152.md#sym-151388)

Комментарий исходника

```
Combine the namespace and token key using the delimiter.
@param InNamespace The namespace. If empty no combination is performed.
@param InTokenKey The token key.
@return The combined key.
```

<a id="sym-151488"></a>

## UE::NamingTokens::Utils::ValidateName

Plugins/Developer/NamingTokens/Source/NamingTokens/Public/Utils/NamingTokenUtils.h, строка 56 · prototype

```
bool UE::NamingTokens::Utils::ValidateName(const FString & InName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0152.md#sym-151389)

Комментарий исходника

```
Validates a name used for a token key or namespace.
```

<a id="sym-151489"></a>

## UAssetDefinition_EditorUtilityNamingTokens::GetAssetClass

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_EditorUtilityNamingTokens.cpp, строка 10 · function

```
TSoftClassPtr<UObject> UAssetDefinition_EditorUtilityNamingTokens::GetAssetClass() const
```

Возвращает результат UEditorUtilityNamingTokens::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UEditorUtilityNamingTokens::StaticClass()
```

<a id="sym-151490"></a>

## UAssetDefinition_EditorUtilityNamingTokens::GetAssetCategories

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_EditorUtilityNamingTokens.cpp, строка 15 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_EditorUtilityNamingTokens::GetAssetCategories() const
```

AST · строки 15–19

```
17 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::Misc) };
18 Возвращает Categories
```

<a id="sym-151491"></a>

## UAssetDefinition_EditorUtilityNamingTokens::GetAssetDisplayName

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_EditorUtilityNamingTokens.cpp, строка 21 · function

```
FText UAssetDefinition_EditorUtilityNamingTokens::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition_EditorUtilityNamingTokens", "AssetDefinition_EditorUtilityNamingTokens_DisplayName", "Naming Tokens Editor Utility". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает NSLOCTEXT("AssetDefinition_EditorUtilityNamingTokens", "AssetDefinition_EditorUtilityNamingTokens_DisplayName", "Naming Tokens Editor Utility")
```

<a id="sym-151492"></a>

## UAssetDefinition_EditorUtilityNamingTokens::GetThumbnailBrush

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_EditorUtilityNamingTokens.cpp, строка 26 · function

```
const FSlateBrush * UAssetDefinition_EditorUtilityNamingTokens::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 26–29

```
28 Возвращает FNamingTokensStyle::Get().GetBrush("ClassThumbnail.NamingTokens")
```

<a id="sym-151493"></a>

## UAssetDefinition_EditorUtilityNamingTokens::GetAssetClass

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_EditorUtilityNamingTokens.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_EditorUtilityNamingTokens::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151489)

<a id="sym-151494"></a>

## UAssetDefinition_EditorUtilityNamingTokens::GetAssetCategories

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_EditorUtilityNamingTokens.h, строка 17 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_EditorUtilityNamingTokens::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151490)

<a id="sym-151495"></a>

## UAssetDefinition_EditorUtilityNamingTokens::GetAssetDisplayName

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_EditorUtilityNamingTokens.h, строка 18 · prototype

```
FText UAssetDefinition_EditorUtilityNamingTokens::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151491)

<a id="sym-151496"></a>

## UAssetDefinition_EditorUtilityNamingTokens::GetThumbnailBrush

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_EditorUtilityNamingTokens.h, строка 19 · prototype

```
const FSlateBrush * UAssetDefinition_EditorUtilityNamingTokens::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151492)

<a id="sym-151497"></a>

## UAssetDefinition_NamingTokens::GetAssetClass

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_NamingTokens.cpp, строка 10 · function

```
TSoftClassPtr<UObject> UAssetDefinition_NamingTokens::GetAssetClass() const
```

Возвращает результат UNamingTokens::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UNamingTokens::StaticClass()
```

<a id="sym-151498"></a>

## UAssetDefinition_NamingTokens::GetAssetCategories

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_NamingTokens.cpp, строка 15 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NamingTokens::GetAssetCategories() const
```

AST · строки 15–19

```
17 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::Misc, NSLOCTEXT("AssetDefinition_NamingTokens", "NamingTokens_CategorySection", "Other"), ECategoryMenuType::Section) };
18 Возвращает Categories
```

<a id="sym-151499"></a>

## UAssetDefinition_NamingTokens::GetAssetDisplayName

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_NamingTokens.cpp, строка 21 · function

```
FText UAssetDefinition_NamingTokens::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition_NamingTokens", "AssetDefinition_NamingTokens_DisplayName", "Naming Tokens". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает NSLOCTEXT("AssetDefinition_NamingTokens", "AssetDefinition_NamingTokens_DisplayName", "Naming Tokens")
```

<a id="sym-151500"></a>

## UAssetDefinition_NamingTokens::GetThumbnailBrush

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_NamingTokens.cpp, строка 26 · function

```
const FSlateBrush * UAssetDefinition_NamingTokens::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 26–29

```
28 Возвращает FNamingTokensStyle::Get().GetBrush("ClassThumbnail.NamingTokens")
```

<a id="sym-151501"></a>

## UAssetDefinition_NamingTokens::GetAssetClass

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_NamingTokens.h, строка 15 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_NamingTokens::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151497)

<a id="sym-151502"></a>

## UAssetDefinition_NamingTokens::GetAssetCategories

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_NamingTokens.h, строка 16 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_NamingTokens::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151498)

<a id="sym-151503"></a>

## UAssetDefinition_NamingTokens::GetAssetDisplayName

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_NamingTokens.h, строка 17 · prototype

```
FText UAssetDefinition_NamingTokens::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151499)

<a id="sym-151504"></a>

## UAssetDefinition_NamingTokens::GetThumbnailBrush

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/AssetDefinition_NamingTokens.h, строка 18 · prototype

```
const FSlateBrush * UAssetDefinition_NamingTokens::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151500)

<a id="sym-151505"></a>

## UE::NamingTokens::Customization::Private::GetErrorVisibilityFromProperty

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.cpp, строка 26 · function

```
EVisibility UE::NamingTokens::Customization::Private::GetErrorVisibilityFromProperty(const TSharedPtr<IPropertyHandle> & InPropertyHandle,const TSharedPtr<FText> & InErrorMessage)
```

AST · строки 26–39

```
28 Если (InPropertyHandle.IsValid() && InErrorMessage.IsValid())
30   Объявляет — FString NamespaceValue;
31   Если (InPropertyHandle->GetValue(NamespaceValue) == FPropertyAccess::Result::Success && Utils::ValidateName(NamespaceValue, *InErrorMessage))
34     Возвращает EVisibility::Collapsed
38 Возвращает EVisibility::Visible
```

<a id="sym-151506"></a>

## UE::NamingTokens::Customization::Private::CreateErrorTooltipMessage

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.cpp, строка 42 · function

```
FText UE::NamingTokens::Customization::Private::CreateErrorTooltipMessage(const TSharedPtr<FText> & InErrorMessage)
```

AST · строки 42–51

```
44 Если (InErrorMessage.IsValid() && !InErrorMessage->IsEmpty())
46   Объявляет — FFormatNamedArguments Args;
47   Вызывает Args.Add(TEXT("Error"), *InErrorMessage)
48   Возвращает FText::Format(LOCTEXT("ValueError", "Error: {Error}. Alphanumeric and '_' characters are allowed."), Args)
50 Возвращает FText::GetEmpty()
```

<a id="sym-151507"></a>

## UE::NamingTokens::Customization::Private::CreateRowWidgetWithError

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.cpp, строка 54 · function

```
void UE::NamingTokens::Customization::Private::CreateRowWidgetWithError(IDetailPropertyRow & InRow,const TSharedPtr<IPropertyHandle> & InPropertyHandle,const TSharedPtr<FText> & InErrorMessage)
```

AST · строки 54–90

```
57 Операция — InRow.CustomWidget() .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(250.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ InPropertyHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Error")) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.AccentRed")) .ToolTipText_Lambda([InErrorMessage]() { return CreateErrorTooltipMessage(InErrorMessage); }) .Visibility_Lambda([InPropertyHandle, InErrorMessage]() { return GetErrorVisibilityFromProperty(InPropertyHandle, InErrorMessage); }) ] ]
```

<a id="sym-151508"></a>

## UE::NamingTokens::Customization::Private::CreateRowWidgetWithError::__anon685355560102

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.cpp, строка 81 · function

```
UE::NamingTokens::Customization::Private::CreateRowWidgetWithError::__anon685355560102()
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [InErrorMessage]
82 Возвращает CreateErrorTooltipMessage(InErrorMessage)
```

<a id="sym-151509"></a>

## UE::NamingTokens::Customization::Private::CreateRowWidgetWithError::__anon685355560202

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.cpp, строка 85 · function

```
UE::NamingTokens::Customization::Private::CreateRowWidgetWithError::__anon685355560202()
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [InPropertyHandle, InErrorMessage]
86 Возвращает GetErrorVisibilityFromProperty(InPropertyHandle, InErrorMessage)
```

<a id="sym-151510"></a>

## FNamingTokensCustomization::CustomizeDetails

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.cpp, строка 93 · function

```
void FNamingTokensCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 93–104

```
95 Записывает в NamespacePropertyHandle значение DetailBuilder.GetProperty(UNamingTokens::GetNamespacePropertyName())
96 Записывает в TokenKeyErrorMessage значение MakeShared<FText>()
97 Если (NamespacePropertyHandle.IsValid())
99   Если (IDetailPropertyRow* Row = DetailBuilder.EditDefaultProperty(NamespacePropertyHandle))
101     Вызывает UE::NamingTokens::Customization::Private::CreateRowWidgetWithError(*Row, NamespacePropertyHandle, TokenKeyErrorMessage)
```

<a id="sym-151511"></a>

## FNamingTokensDataCustomization::CustomizeHeader

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.cpp, строка 106 · function

```
void FNamingTokensDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 106–137

```
109 Записывает в CustomizationUtilsPtr значение &CustomizationUtils
110 Записывает в NamespaceErrorMessage значение MakeShared<FText>()
112 Если (const UNamingTokens* OwningTokens = GetOwningNamingTokens())
114   Записывает в OwningBlueprint значение UBlueprint::GetBlueprintFromClass(OwningTokens->GetClass())
115   Если (OwningBlueprint.IsValid())
117     Записывает в FunctionNameHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNamingTokenData, FunctionName))
118     Вызывает check(FunctionNameHandle.IsValid())
120     Записывает в TokenKeyHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FNamingTokenData, TokenKey))
121     Вызывает check(TokenKeyHandle.IsValid())
128 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ PropertyHandle->CreatePropertyValueWidget(/* bDisplayDefaultPropertyButtons (adds identical options) */ false) ]
```

<a id="sym-151512"></a>

## FNamingTokensDataCustomization::CustomizeChildren

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.cpp, строка 139 · function

```
void FNamingTokensDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 139–231

```
142 Если (!FunctionNameHandle.IsValid() || !TokenKeyHandle.IsValid())
144   Завершает вызов без значения
147 Объявляет — const bool bShouldApplyCustomization = OwningBlueprint.IsValid();
149 Если (bShouldApplyCustomization)
151   Объявляет — const TArray<UFunction*> Functions = GetAvailableFunctions();
152   Перебор — for (const UFunction* Function : Functions)
154     Вызывает FunctionNames.Add(MakeShared<FString>(Function->GetName()))
157   Объявляет — FString CurrentValue;
158   Вызывает FunctionNameHandle->GetValue(CurrentValue)
161   Перебор — for (const TSharedPtr<FString>& Name : FunctionNames)
163     Если (*Name == CurrentValue)
165       Записывает в SelectedFunctionName значение Name
166       Выходит из ближайшего цикла или switch — break;
170   Вызывает FunctionNameHandle->MarkHiddenByCustomization()
173 Объявляет — uint32 NumChildren = 0;
174 Вызывает PropertyHandle->GetNumChildren(NumChildren)
176 Цикл — for (uint32 ChildNum = 0; ChildNum < NumChildren; ++ChildNum)
178   Объявляет — const TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildNum);
179   Если (!ChildHandle.IsValid() || (bShouldApplyCustomization && ChildHandle->GetProperty() == FunctionNameHandle->GetProperty()))
181     Переходит к следующей итерации — continue;
183   Объявляет — IDetailPropertyRow& Row = ChildBuilder.AddProperty(ChildHandle.ToSharedRef());
185   Если (ChildHandle->GetProperty() == TokenKeyHandle->GetProperty())
187     Вызывает UE::NamingTokens::Customization::Private::CreateRowWidgetWithError(Row, TokenKeyHandle, NamespaceErrorMessage)
191 Если (!bShouldApplyCustomization)
193   Завершает вызов без значения
196 Объявляет — FDetailWidgetRow& HeaderRow = ChildBuilder.AddProperty(FunctionNameHandle.ToSharedRef()).CustomWidget();
197 Операция — HeaderRow.NameContent() [ FunctionNameHandle->CreatePropertyNameWidget() ]
201 Операция — HeaderRow.ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&FunctionNames) .OnGenerateWidget(this, &FNamingTokensDataCustomization::MakeComboBoxWidget) .OnSelectionChanged(this, &FNamingTokensDataCustomization::OnFunctionSelected, FunctionNameHandle) .InitiallySelectedItem(SelectedFunctionName) [ SNew(STextBlock) .Text(this, &FNamingTokensDataCustomization::GetSelectedFunctionText) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("PListEditor.Button_AddToArray")) ] .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("AddFunction", "Create and assign a new function graph for evaluating tokens.\nThis requires a valid Token Key entered.")) .OnClicked(this, &FNamingTokensDataCustomization::OnAddFunctionClicked) .IsEnabled(this, &FNamingTokensDataCustomization::CanAddFunction) ] ]
```

<a id="sym-151513"></a>

## FNamingTokensDataCustomization::GetOwningNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.cpp, строка 233 · function

```
UNamingTokens * FNamingTokensDataCustomization::GetOwningNamingTokens() const
```

AST · строки 233–252

```
235 Если (CustomizationUtilsPtr)
237   Объявляет — const TSharedPtr<IPropertyUtilities> PropertyUtilities = CustomizationUtilsPtr->GetPropertyUtilities();
238   Если (PropertyUtilities.IsValid())
240     Объявляет — const TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized = PropertyUtilities->GetSelectedObjects();
242     Если (ObjectsBeingCustomized.Num() == 1)
244       Если (UNamingTokens* Tokens = Cast<UNamingTokens>(ObjectsBeingCustomized[0]))
246         Возвращает Tokens
251 Возвращает nullptr
```

<a id="sym-151514"></a>

## FNamingTokensDataCustomization::GetAvailableFunctions

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.cpp, строка 254 · function

```
TArray<UFunction * > FNamingTokensDataCustomization::GetAvailableFunctions() const
```

AST · строки 254–271

```
256 Объявляет — TArray<UFunction*> Result;
257 Если (OwningBlueprint.IsValid())
259   Цикл — for (TFieldIterator<UFunction> It(OwningBlueprint->SkeletonGeneratedClass ? OwningBlueprint->SkeletonGeneratedClass : OwningBlueprint->GeneratedClass, EFieldIteratorFlags::IncludeSuper); It; ++It)
263     Если (UE::NamingTokens::Utils::ValidateTokenFunction(*It))
265       Вызывает Result.Add(*It)
270 Возвращает Result
```

<a id="sym-151515"></a>

## FNamingTokensDataCustomization::MakeComboBoxWidget

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.cpp, строка 273 · function

```
TSharedRef<SWidget> FNamingTokensDataCustomization::MakeComboBoxWidget(TSharedPtr<FString> InItem)
```

AST · строки 273–277

```
275 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem))
```

<a id="sym-151516"></a>

## FNamingTokensDataCustomization::OnFunctionSelected

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.cpp, строка 279 · function

```
void FNamingTokensDataCustomization::OnFunctionSelected(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo,TSharedPtr<IPropertyHandle> InFunctionNameHandle)
```

AST · строки 279–287

```
282 Если (NewValue.IsValid())
284   Записывает в SelectedFunctionName значение NewValue
285   Вызывает InFunctionNameHandle->SetValue(*NewValue)
```

<a id="sym-151517"></a>

## FNamingTokensDataCustomization::GetSelectedFunctionText

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.cpp, строка 289 · function

```
FText FNamingTokensDataCustomization::GetSelectedFunctionText() const
```

AST · строки 289–292

```
291 Возвращает SelectedFunctionName.IsValid() ? FText::FromString(*SelectedFunctionName) : FText::FromString(TEXT("Select Function"))
```

<a id="sym-151518"></a>

## FNamingTokensDataCustomization::OnAddFunctionClicked

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.cpp, строка 294 · function

```
FReply FNamingTokensDataCustomization::OnAddFunctionClicked()
```

AST · строки 294–307

```
296 Если (UBlueprint* Blueprint = OwningBlueprint.Get())
298   Объявляет — FString TokenKey;
299   Вызывает TokenKeyHandle->GetValue(TokenKey)
300   Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateTokenGraph", "Create Token Graph"));
302   Объявляет — const FName NewFunctionName = UE::NamingTokens::Utils::Editor::Private::CreateNewTokenGraph(Blueprint, TokenKey);
303   Вызывает FunctionNameHandle->SetValue(NewFunctionName)
306 Возвращает FReply::Handled()
```

<a id="sym-151519"></a>

## FNamingTokensDataCustomization::CanAddFunction

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.cpp, строка 309 · function

```
bool FNamingTokensDataCustomization::CanAddFunction() const
```

AST · строки 309–335

```
311 Объявляет — FString TokenKey;
312 Если (TokenKeyHandle.IsValid())
314   Вызывает TokenKeyHandle->GetValue(TokenKey)
316   Объявляет — FText ErrorMessage;
317   Если (!UE::NamingTokens::Utils::ValidateName(TokenKey, ErrorMessage))
319     Возвращает false
322   Объявляет — const FString BaseFunctionName = UE::NamingTokens::Utils::Editor::Private::CreateBaseTokenFunctionName(TokenKey);
325   Перебор — for (const TSharedPtr<FString>& FunctionName : FunctionNames)
327     Если (FunctionName.IsValid() && **FunctionName == BaseFunctionName)
329       Возвращает false
334 Возвращает !TokenKey.IsEmpty()
```

<a id="sym-151520"></a>

## FNamingTokensCustomization::MakeInstance

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.h, строка 17 · function

```
TSharedRef<IDetailCustomization> FNamingTokensCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FNamingTokensCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает MakeShareable(new FNamingTokensCustomization)
```

<a id="sym-151521"></a>

## FNamingTokensCustomization::CustomizeDetails

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.h, строка 22 · prototype

```
void FNamingTokensCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0152.md#sym-151510)

<a id="sym-151522"></a>

## FNamingTokensDataCustomization::MakeInstance

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.h, строка 34 · function

```
TSharedRef<IPropertyTypeCustomization> FNamingTokensDataCustomization::MakeInstance()
```

AST · строки 34–37

```
36 Возвращает MakeShareable(new FNamingTokensDataCustomization())
```

<a id="sym-151523"></a>

## FNamingTokensDataCustomization::CustomizeHeader

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.h, строка 39 · prototype

```
void FNamingTokensDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0152.md#sym-151511)

<a id="sym-151524"></a>

## FNamingTokensDataCustomization::CustomizeChildren

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.h, строка 40 · prototype

```
void FNamingTokensDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0152.md#sym-151512)

<a id="sym-151525"></a>

## FNamingTokensDataCustomization::GetOwningNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.h, строка 43 · prototype

```
UNamingTokens * FNamingTokensDataCustomization::GetOwningNamingTokens() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151513)

Комментарий исходника

```
The naming tokens owning this customization.
```

<a id="sym-151526"></a>

## FNamingTokensDataCustomization::GetAvailableFunctions

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.h, строка 47 · prototype

```
TArray<UFunction * > FNamingTokensDataCustomization::GetAvailableFunctions() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151514)

Комментарий исходника

```
Available functions which can be assigned to naming tokens.
```

<a id="sym-151527"></a>

## FNamingTokensDataCustomization::MakeComboBoxWidget

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.h, строка 49 · prototype

```
TSharedRef<SWidget> FNamingTokensDataCustomization::MakeComboBoxWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0152.md#sym-151515)

Комментарий исходника

```
Make the combo box for selecting functions.
```

<a id="sym-151528"></a>

## FNamingTokensDataCustomization::OnFunctionSelected

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.h, строка 51 · prototype

```
void FNamingTokensDataCustomization::OnFunctionSelected(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo,TSharedPtr<IPropertyHandle> InFunctionNameHandle)
```

[Разбор связанной реализации](symbols-0152.md#sym-151516)

Комментарий исходника

```
When the user selects a function.
```

<a id="sym-151529"></a>

## FNamingTokensDataCustomization::GetSelectedFunctionText

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.h, строка 56 · prototype

```
FText FNamingTokensDataCustomization::GetSelectedFunctionText() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151517)

Комментарий исходника

```
The text of the currently selected function.
```

<a id="sym-151530"></a>

## FNamingTokensDataCustomization::OnAddFunctionClicked

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.h, строка 58 · prototype

```
FReply FNamingTokensDataCustomization::OnAddFunctionClicked()
```

[Разбор связанной реализации](symbols-0152.md#sym-151518)

Комментарий исходника

```
User clicked the button to add a new function.
```

<a id="sym-151531"></a>

## FNamingTokensDataCustomization::CanAddFunction

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Customization/NamingTokensCustomization.h, строка 60 · prototype

```
bool FNamingTokensDataCustomization::CanAddFunction() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151519)

Комментарий исходника

```
If a new function can be added.
```

<a id="sym-151532"></a>

## UEditorUtilityNamingTokens::UEditorUtilityNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/EditorUtilityNamingTokens.cpp, строка 9 · function

```
UEditorUtilityNamingTokens::UEditorUtilityNamingTokens()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-151533"></a>

## UEditorUtilityNamingTokens::PostLoad

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/EditorUtilityNamingTokens.cpp, строка 13 · function

```
void UEditorUtilityNamingTokens::PostLoad()
```

AST · строки 13–18

```
15 Вызывает Super::PostLoad()
17 Вызывает FEditorToolDelegates::OnEditorToolStarted.Broadcast(GetClass()->GetName())
```

<a id="sym-151534"></a>

## UEditorUtilityNamingTokens::IsEditorOnly

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/EditorUtilityNamingTokens.cpp, строка 20 · function

```
bool UEditorUtilityNamingTokens::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-151535"></a>

## UEditorUtilityNamingTokensFactory::UEditorUtilityNamingTokensFactory

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/EditorUtilityNamingTokensFactory.cpp, строка 14 · function

```
UEditorUtilityNamingTokensFactory::UEditorUtilityNamingTokensFactory()
```

AST · строки 14–20

```
16 Записывает в SupportedClass значение UEditorUtilityNamingTokens::StaticClass()
18 Записывает в bCreateNew значение true
19 Записывает в bEditAfterNew значение true
```

<a id="sym-151536"></a>

## UEditorUtilityNamingTokensFactory::FactoryCreateNew

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/EditorUtilityNamingTokensFactory.cpp, строка 22 · function

```
UObject * UEditorUtilityNamingTokensFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–37

```
24 Объявляет — UClass* ParentClass = SupportedClass;
25 Вызывает check(InClass->IsChildOf(ParentClass))
27 Объявляет — UBlueprint* NewBP = FKismetEditorUtilities::CreateBlueprint( ParentClass, InParent, InName, BPTYPE_Normal, UEditorUtilityBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass() );
36 Возвращает NewBP
```

<a id="sym-151537"></a>

## UEditorUtilityNamingTokensFactory::UEditorUtilityNamingTokensFactory

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/EditorUtilityNamingTokensFactory.h, строка 17 · prototype

```
UEditorUtilityNamingTokensFactory::UEditorUtilityNamingTokensFactory()
```

[Разбор связанной реализации](symbols-0152.md#sym-151535)

<a id="sym-151538"></a>

## UEditorUtilityNamingTokensFactory::FactoryCreateNew

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/EditorUtilityNamingTokensFactory.h, строка 19 · prototype

```
UObject * UEditorUtilityNamingTokensFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0152.md#sym-151536)

<a id="sym-151539"></a>

## FNamingTokensEditorModule::StartupModule

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/NamingTokensEditorModule.cpp, строка 12 · function

```
void FNamingTokensEditorModule::StartupModule()
```

AST · строки 12–25

```
14 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
16 Вызывает PropertyModule.RegisterCustomClassLayout( UNamingTokens::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FNamingTokensCustomization::MakeInstance) )
21 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FNamingTokenData::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FNamingTokensDataCustomization::MakeInstance))
24 Вызывает FNamingTokensStyle::Get()
```

<a id="sym-151540"></a>

## FNamingTokensEditorModule::ShutdownModule

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/NamingTokensEditorModule.cpp, строка 27 · function

```
void FNamingTokensEditorModule::ShutdownModule()
```

AST · строки 27–37

```
29 Если (UObjectInitialized() && !IsEngineExitRequested())
31   Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
33     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(UNamingTokens::StaticClass()->GetFName())
34     Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(FNamingTokenData::StaticStruct()->GetFName())
```

<a id="sym-151541"></a>

## FNamingTokensEditorModule::StartupModule

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/NamingTokensEditorModule.h, строка 11 · prototype

```
void FNamingTokensEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151539)

<a id="sym-151542"></a>

## FNamingTokensEditorModule::ShutdownModule

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/NamingTokensEditorModule.h, строка 12 · prototype

```
void FNamingTokensEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151540)

<a id="sym-151543"></a>

## FNamingTokensStyle::Get

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/NamingTokensStyle.cpp, строка 12 · function

```
FNamingTokensStyle & FNamingTokensStyle::Get()
```

Границы Ctags · строки 12–16

```
14 Объявляет — static FNamingTokensStyle Inst;
15 Возвращает Inst
```

<a id="sym-151544"></a>

## FNamingTokensStyle::FNamingTokensStyle

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/NamingTokensStyle.cpp, строка 18 · function

```
FNamingTokensStyle::FNamingTokensStyle()
```

AST · строки 18–32

```
19 Инициализирует — : FSlateStyleSet(StyleName)
22 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
23 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
25 Объявляет — const FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("NamingTokens"))->GetContentDir();
26 Вызывает SetContentRoot(ContentDir)
28 Вызывает Set("ClassIcon.NamingTokens", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/Token_16.svg")), Icon16x16))
29 Вызывает Set("ClassThumbnail.NamingTokens", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/Token_64.svg")), Icon64x64))
31 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-151545"></a>

## FNamingTokensStyle::~FNamingTokensStyle

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/NamingTokensStyle.cpp, строка 34 · function

```
FNamingTokensStyle::~FNamingTokensStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-151546"></a>

## FNamingTokensStyle::Get

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/NamingTokensStyle.h, строка 15 · prototype

```
FNamingTokensStyle & FNamingTokensStyle::Get()
```

[Разбор связанной реализации](symbols-0152.md#sym-151543)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-151547"></a>

## FNamingTokensStyle::FNamingTokensStyle

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/NamingTokensStyle.h, строка 18 · prototype

```
FNamingTokensStyle::FNamingTokensStyle()
```

[Разбор связанной реализации](symbols-0152.md#sym-151544)

<a id="sym-151548"></a>

## FNamingTokensStyle::~FNamingTokensStyle

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/NamingTokensStyle.h, строка 19 · prototype

```
FNamingTokensStyle::~FNamingTokensStyle()
```

[Разбор связанной реализации](symbols-0152.md#sym-151545)

<a id="sym-151549"></a>

## UE::NamingTokens::Utils::Editor::Private::CreateBaseTokenFunctionName

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Utils/NamingTokensEditorUtils.cpp, строка 9 · function

```
FString UE::NamingTokens::Utils::Editor::Private::CreateBaseTokenFunctionName(const FString & InTokenKey)
```

Границы Ctags · строки 9–12

```
11 Возвращает TEXT("ProcessToken_") + InTokenKey
```

<a id="sym-151550"></a>

## UE::NamingTokens::Utils::Editor::Private::CreateNewTokenGraph

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Utils/NamingTokensEditorUtils.cpp, строка 14 · function

```
FName UE::NamingTokens::Utils::Editor::Private::CreateNewTokenGraph(UBlueprint * InBlueprint,const FString & InTokenKey)
```

Границы Ctags · строки 14–31

```
16 Вызывает check(InBlueprint)
18 Объявляет — const FString BaseName = CreateBaseTokenFunctionName(InTokenKey);
19 Объявляет — const FName FunctionName = FBlueprintEditorUtils::GenerateUniqueGraphName(InBlueprint, BaseName);
21 Вызывает InBlueprint->Modify()
23 Объявляет — UEdGraph* NewGraph = FBlueprintEditorUtils::CreateNewGraph(InBlueprint, FunctionName, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
25 Объявляет — UFunction* FunctionSignature = UE::NamingTokens::Utils::GetProcessTokenFunctionSignature();
27 Вызывает FBlueprintEditorUtils::AddFunctionGraph<UFunction>(InBlueprint, NewGraph, /*bIsUserCreated=*/ true, FunctionSignature)
28 Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(NewGraph)
30 Возвращает FunctionName
```

<a id="sym-151551"></a>

## UE::NamingTokens::Utils::Editor::Private::CreateBaseTokenFunctionName

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Utils/NamingTokensEditorUtils.h, строка 12 · prototype

```
FString UE::NamingTokens::Utils::Editor::Private::CreateBaseTokenFunctionName(const FString & InTokenKey)
```

[Разбор связанной реализации](symbols-0152.md#sym-151549)

Комментарий исходника

```
Create the default function token name to use, before unique naming adjustments.
```

<a id="sym-151552"></a>

## UE::NamingTokens::Utils::Editor::Private::CreateNewTokenGraph

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Private/Utils/NamingTokensEditorUtils.h, строка 15 · prototype

```
FName UE::NamingTokens::Utils::Editor::Private::CreateNewTokenGraph(UBlueprint * InBlueprint,const FString & InTokenKey)
```

[Разбор связанной реализации](symbols-0152.md#sym-151550)

Комментарий исходника

```
Creates a new k2 graph in a blueprint for a given token key.
```

<a id="sym-151553"></a>

## UEditorUtilityNamingTokens::UEditorUtilityNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Public/EditorUtilityNamingTokens.h, строка 20 · prototype

```
UE_API UEditorUtilityNamingTokens::UEditorUtilityNamingTokens()
```

[Разбор связанной реализации](symbols-0152.md#sym-151532)

<a id="sym-151554"></a>

## UEditorUtilityNamingTokens::PostLoad

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Public/EditorUtilityNamingTokens.h, строка 22 · prototype

```
UE_API void UEditorUtilityNamingTokens::PostLoad()
```

[Разбор связанной реализации](symbols-0152.md#sym-151533)

<a id="sym-151555"></a>

## UEditorUtilityNamingTokens::IsEditorOnly

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/Public/EditorUtilityNamingTokens.h, строка 24 · prototype

```
UE_API bool UEditorUtilityNamingTokens::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151534)

<a id="sym-151556"></a>

## UNamingTokensEditableText::UNamingTokensEditableText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 10 · function

```
UNamingTokensEditableText::UNamingTokensEditableText()
```

AST · строки 10–14

```
12 Записывает в ArgumentStyle значение FNamingTokensStringSyntaxHighlighterMarshaller::GetDefaultArgumentStyle()
13 Записывает в BackgroundColor значение FLinearColor(0, 0, 0, 0)
```

<a id="sym-151557"></a>

## UNamingTokensEditableText::GetResolvedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 16 · function

```
const FText & UNamingTokensEditableText::GetResolvedText() const
```

Границы Ctags · строки 16–20

```
18 Вызывает check(MyNamingTokensEditableText.IsValid())
19 Возвращает MyNamingTokensEditableText->GetResolvedText()
```

<a id="sym-151558"></a>

## UNamingTokensEditableText::GetTokenizedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 22 · function

```
const FText & UNamingTokensEditableText::GetTokenizedText() const
```

Границы Ctags · строки 22–26

```
24 Вызывает check(MyNamingTokensEditableText.IsValid())
25 Возвращает MyNamingTokensEditableText->GetTokenizedText()
```

<a id="sym-151559"></a>

## UNamingTokensEditableText::SetWidgetArgumentStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 28 · function

```
void UNamingTokensEditableText::SetWidgetArgumentStyle(const FTextBlockStyle & InWidgetStyle)
```

AST · строки 28–35

```
30 Записывает в ArgumentStyle значение InWidgetStyle
31 Если (MyNamingTokensEditableText.IsValid())
33   Вызывает MyNamingTokensEditableText->SetArgumentStyle(&InWidgetStyle)
```

<a id="sym-151560"></a>

## UNamingTokensEditableText::SetBackgroundColor

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 37 · function

```
void UNamingTokensEditableText::SetBackgroundColor(const FSlateColor & InColor)
```

AST · строки 37–45

```
39 Записывает в BackgroundColor значение InColor
40 Если (MyNamingTokensEditableText.IsValid() && EditableTextBoxStyle.IsValid())
42   Вызывает EditableTextBoxStyle->SetBackgroundColor(InColor)
43   Вызывает MyNamingTokensEditableText->SetNormalStyle(EditableTextBoxStyle.Get())
```

<a id="sym-151561"></a>

## UNamingTokensEditableText::SetContexts

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 47 · function

```
void UNamingTokensEditableText::SetContexts(const TArray<UObject * > & InContexts)
```

Выполняет присваивание Contexts из InContexts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в Contexts значение InContexts
```

<a id="sym-151562"></a>

## UNamingTokensEditableText::SetDisplayTokenIcon

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 52 · function

```
void UNamingTokensEditableText::SetDisplayTokenIcon(bool bValue)
```

Выполняет присваивание bDisplayTokenIcon из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в bDisplayTokenIcon значение bValue
```

<a id="sym-151563"></a>

## UNamingTokensEditableText::SetDisplayErrorMessage

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 57 · function

```
void UNamingTokensEditableText::SetDisplayErrorMessage(bool bValue)
```

Выполняет присваивание bDisplayErrorMessage из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в bDisplayErrorMessage значение bValue
```

<a id="sym-151564"></a>

## UNamingTokensEditableText::SetDisplayBorderImage

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 62 · function

```
void UNamingTokensEditableText::SetDisplayBorderImage(bool bValue)
```

Выполняет присваивание bDisplayBorderImage из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в bDisplayBorderImage значение bValue
```

<a id="sym-151565"></a>

## UNamingTokensEditableText::GetDisplayTokenIcon

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 67 · function

```
bool UNamingTokensEditableText::GetDisplayTokenIcon() const
```

AST · строки 67–70

```
69 Возвращает bDisplayTokenIcon
```

<a id="sym-151566"></a>

## UNamingTokensEditableText::GetDisplayErrorMessage

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 72 · function

```
bool UNamingTokensEditableText::GetDisplayErrorMessage() const
```

AST · строки 72–75

```
74 Возвращает bDisplayErrorMessage
```

<a id="sym-151567"></a>

## UNamingTokensEditableText::GetDisplayBorderImage

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 77 · function

```
bool UNamingTokensEditableText::GetDisplayBorderImage() const
```

AST · строки 77–80

```
79 Возвращает bDisplayBorderImage
```

<a id="sym-151568"></a>

## UNamingTokensEditableText::SetCanDisplayResolvedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 82 · function

```
void UNamingTokensEditableText::SetCanDisplayResolvedText(bool bValue)
```

Выполняет присваивание bCanDisplayResolvedText из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в bCanDisplayResolvedText значение bValue
```

<a id="sym-151569"></a>

## UNamingTokensEditableText::GetCanDisplayResolvedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 87 · function

```
bool UNamingTokensEditableText::GetCanDisplayResolvedText() const
```

AST · строки 87–90

```
89 Возвращает bCanDisplayResolvedText
```

<a id="sym-151570"></a>

## UNamingTokensEditableText::SetShowUnknownTokenWarning

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 92 · function

```
void UNamingTokensEditableText::SetShowUnknownTokenWarning(bool bValue)
```

AST · строки 92–99

```
94 Записывает в bShowUnknownTokenWarning значение bValue
95 Если (MyNamingTokensEditableText.IsValid())
97   Вызывает MyNamingTokensEditableText->SetShowUnknownTokenWarning(bValue)
```

<a id="sym-151571"></a>

## UNamingTokensEditableText::GetShowUnknownTokenWarning

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 101 · function

```
bool UNamingTokensEditableText::GetShowUnknownTokenWarning() const
```

AST · строки 101–104

```
103 Возвращает bShowUnknownTokenWarning
```

<a id="sym-151572"></a>

## UNamingTokensEditableText::SetShowUnsetTokenWarning

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 106 · function

```
void UNamingTokensEditableText::SetShowUnsetTokenWarning(bool bValue)
```

AST · строки 106–113

```
108 Записывает в bShowUnsetTokenWarning значение bValue
109 Если (MyNamingTokensEditableText.IsValid())
111   Вызывает MyNamingTokensEditableText->SetShowUnsetTokenWarning(bValue)
```

<a id="sym-151573"></a>

## UNamingTokensEditableText::GetShowUnsetTokenWarning

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 115 · function

```
bool UNamingTokensEditableText::GetShowUnsetTokenWarning() const
```

AST · строки 115–118

```
117 Возвращает bShowUnsetTokenWarning
```

<a id="sym-151574"></a>

## UNamingTokensEditableText::PostEditChangeProperty

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 121 · function

```
void UNamingTokensEditableText::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 121–136

```
123 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
125 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UNamingTokensEditableText, Text) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UNamingTokensEditableText, bDisplayResolvedTextInDesigner))
129 Если (MyNamingTokensEditableText.IsValid())
131   Вызывает MyNamingTokensEditableText->SetTokenizedText(Text)
133 Вызывает SynchronizeProperties()
135 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-151575"></a>

## UNamingTokensEditableText::RebuildWidget

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 139 · function

```
TSharedRef<SWidget> UNamingTokensEditableText::RebuildWidget()
```

AST · строки 139–175

```
142 Записывает в EditableTextBoxStyle значение MakeShared<FEditableTextBoxStyle>(FAppStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox"))
143 Вызывает EditableTextBoxStyle->SetTextStyle(WidgetStyle)
144 Вызывает EditableTextBoxStyle->SetBackgroundColor(BackgroundColor)
149 Вызывает MyNamingTokensEditableText.Reset()
150 Вызывает OnPreEvaluateNamingTokensCallback()
153 Записывает в MyNamingTokensEditableText значение SNew(SNamingTokensEditableTextBox) .Text(GetText()) .IsReadOnly(GetIsReadOnly()) .CanDisplayResolvedText(MakeAttributeUObject(this, &UNamingTokensEditableText::CanDisplayResolvedTextAttribute)) .AllowMultiLine(bIsMultiline) .Style(&*EditableTextBoxStyle) .ArgumentStyle(&ArgumentStyle) .FilterArgs(FilterArgs) .Contexts(Contexts) .EnableSuggestionDropdown(bEnableSuggestionDropdown) .NamespaceSuggestionPriority(NamespaceSuggestionPriority) .DisplayTokenIcon_UObject(this, &UNamingTokensEditableText::GetDisplayTokenIcon) .DisplayErrorMessage_UObject(this, &UNamingTokensEditableText::GetDisplayErrorMessage) .DisplayBorderImage_UObject(this, &UNamingTokensEditableText::GetDisplayBorderImage) .ShowUnknownTokenWarning(bShowUnknownTokenWarning) .ShowUnsetTokenWarning(bShowUnsetTokenWarning) .OnPreEvaluateNamingTokens_UObject(this, &UNamingTokensEditableText::OnPreEvaluateNamingTokensCallback)
172 Записывает в MyMultiLineEditableText значение MyNamingTokensEditableText->GetEditableText()
174 Возвращает MyNamingTokensEditableText.ToSharedRef()
```

<a id="sym-151576"></a>

## UNamingTokensEditableText::SynchronizeProperties

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 177 · function

```
void UNamingTokensEditableText::SynchronizeProperties()
```

AST с фрагментами · строки 177–210

```
180 Вызывает UWidget::SynchronizeProperties()
182 Если (!MyMultiLineEditableText.IsValid())
184   Завершает вызов без значения
186 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TAttribute<FText> HintTextBinding = PROPERTY_BINDING(FText, HintText);
188 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS EditableTextBoxStyle->SetTextStyle(WidgetStyle);
191 Вызывает MyNamingTokensEditableText->SetNormalStyle(&*EditableTextBoxStyle)
192 Вызывает MyNamingTokensEditableText->SetArgumentStyle(&ArgumentStyle)
193 Вызывает MyNamingTokensEditableText->SetEnableSuggestionDropdown(bEnableSuggestionDropdown)
194 Вызывает MyNamingTokensEditableText->SetFullyQualifyFilteredNamespaces(bFullyQualifyFilteredNamespaces)
195 Вызывает MyNamingTokensEditableText->SetNamespaceSuggestionPriority(NamespaceSuggestionPriority)
196 Вызывает MyNamingTokensEditableText->SetShowUnknownTokenWarning(bShowUnknownTokenWarning)
197 Вызывает MyNamingTokensEditableText->SetShowUnsetTokenWarning(bShowUnsetTokenWarning)
199 Вызывает MyMultiLineEditableText->SetText(MyNamingTokensEditableText->GetBoundText())
200 Вызывает MyMultiLineEditableText->SetHintText(HintTextBinding)
201 Вызывает MyMultiLineEditableText->SetAllowContextMenu(AllowContextMenu)
202 Вызывает MyMultiLineEditableText->SetIsReadOnly(GetIsReadOnly())
203 Вызывает MyMultiLineEditableText->SetVirtualKeyboardDismissAction(VirtualKeyboardDismissAction)
204 Вызывает MyMultiLineEditableText->SetSelectAllTextWhenFocused(GetSelectAllTextWhenFocused())
205 Вызывает MyMultiLineEditableText->SetClearTextSelectionOnFocusLoss(GetClearTextSelectionOnFocusLoss())
206 Вызывает MyMultiLineEditableText->SetRevertTextOnEscape(GetRevertTextOnEscape())
207 Вызывает MyMultiLineEditableText->SetClearKeyboardFocusOnCommit(GetClearKeyboardFocusOnCommit())
209 Вызывает Super::SynchronizeTextLayoutProperties(*MyMultiLineEditableText)
```

<a id="sym-151577"></a>

## UNamingTokensEditableText::ReleaseSlateResources

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 212 · function

```
void UNamingTokensEditableText::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 212–216

```
214 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
215 Вызывает MyNamingTokensEditableText.Reset()
```

<a id="sym-151578"></a>

## UNamingTokensEditableText::CanDisplayResolvedTextAttribute

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 218 · function

```
bool UNamingTokensEditableText::CanDisplayResolvedTextAttribute() const
```

AST · строки 218–233

```
220 Если (GetCanDisplayResolvedText())
222   Ветка препроцессора — #if WITH_EDITOR
223     Если (IsDesignTime())
225       Возвращает bDisplayResolvedTextInDesigner
229   Возвращает true
232 Возвращает false
```

<a id="sym-151579"></a>

## UNamingTokensEditableText::OnPreEvaluateNamingTokensCallback

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensEditableText.cpp, строка 235 · function

```
void UNamingTokensEditableText::OnPreEvaluateNamingTokensCallback()
```

AST · строки 235–244

```
237 Вызывает OnPreEvaluateNamingTokens.Broadcast()
239 Если (MyNamingTokensEditableText.IsValid())
241   Вызывает MyNamingTokensEditableText->SetFilterArgs(FilterArgs)
242   Вызывает MyNamingTokensEditableText->SetContexts(Contexts)
```

<a id="sym-151580"></a>

## FNamingTokensStringSyntaxHighlighterMarshaller::Create

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensStringSyntaxHighlighterMarshaller.cpp, строка 22 · function

```
TSharedRef<FNamingTokensStringSyntaxHighlighterMarshaller> FNamingTokensStringSyntaxHighlighterMarshaller::Create(const FSyntaxTextStyle & InSyntaxTextStyle)
```

AST · строки 22–33

```
24 Объявляет — TArray<FSyntaxTokenizer::FRule> TokenizerRules;
27 Перебор — for(const TCHAR* Operator : Operators)
29   Вызывает TokenizerRules.Emplace(FSyntaxTokenizer::FRule(Operator))
32 Возвращает MakeShared<FNamingTokensStringSyntaxHighlighterMarshaller>(FSyntaxTokenizer::Create(TokenizerRules), InSyntaxTextStyle)
```

<a id="sym-151581"></a>

## FNamingTokensStringSyntaxHighlighterMarshaller::GetDefaultNormalStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensStringSyntaxHighlighterMarshaller.cpp, строка 35 · function

```
const FTextBlockStyle & FNamingTokensStringSyntaxHighlighterMarshaller::GetDefaultNormalStyle()
```

Границы Ctags · строки 35–39

```
37 Объявляет — static FTextBlockStyle DefaultNormalStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>(TEXT("NormalText"));
38 Возвращает DefaultNormalStyle
```

<a id="sym-151582"></a>

## FNamingTokensStringSyntaxHighlighterMarshaller::GetDefaultArgumentStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensStringSyntaxHighlighterMarshaller.cpp, строка 41 · function

```
const FTextBlockStyle & FNamingTokensStringSyntaxHighlighterMarshaller::GetDefaultArgumentStyle()
```

Границы Ctags · строки 41–48

```
43 Объявляет — static FTextBlockStyle DefaultArgumentStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>(TEXT("NormalText"));
44 Вызывает DefaultArgumentStyle.SetFont(DEFAULT_FONT("Bold", FStarshipCoreStyle::RegularTextSize)) .SetColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f))
47 Возвращает DefaultArgumentStyle
```

<a id="sym-151583"></a>

## FNamingTokensStringSyntaxHighlighterMarshaller::ParseTokens

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensStringSyntaxHighlighterMarshaller.cpp, строка 50 · function

```
void FNamingTokensStringSyntaxHighlighterMarshaller::ParseTokens(const FString & SourceString,FTextLayout & TargetTextLayout,TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines)
```

AST · строки 50–115

```
52 Операция — enum class EParseState : uint8 { None, LookingForArgument, }
58 Объявляет — TArray<FTextLayout::FNewLineData> LinesToAdd;
59 Вызывает LinesToAdd.Reserve(TokenizedLines.Num())
62 Объявляет — EParseState ParseState = EParseState::None;
63 Перебор — for(const ISyntaxTokenizer::FTokenizedLine& TokenizedLine : TokenizedLines)
65   Объявляет — TSharedRef<FString> ModelString = MakeShared<FString>();
66   Объявляет — TArray<TSharedRef<IRun>> Runs;
68   Перебор — for(const ISyntaxTokenizer::FToken& Token : TokenizedLine.Tokens)
70     Объявляет — const FStringView TokenText(*SourceString + Token.Range.BeginIndex, Token.Range.Len());
72     Объявляет — const FTextRange ModelRange(ModelString->Len(), ModelString->Len() + TokenText.Len());
73     Вызывает ModelString->Append(TokenText)
75     Объявляет — FRunInfo RunInfo(TEXT("SyntaxHighlight.Template.Normal"));
76     Объявляет — FTextBlockStyle TextBlockStyle = SyntaxTextStyle.NormalTextStyle;
78     Объявляет — bool bHasMatchedSyntax = false;
79     Если (Token.Type == ISyntaxTokenizer::ETokenType::Syntax)
81       Если (ParseState == EParseState::None && TokenText == TEXT("{"))
83         Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.Template.Argument")
84         Записывает в TextBlockStyle значение SyntaxTextStyle.ArgumentTextStyle
85         Записывает в ParseState значение EParseState::LookingForArgument
86         Записывает в bHasMatchedSyntax значение true
88       Иначе
88         Если (ParseState == EParseState::LookingForArgument && TokenText == TEXT("}"))
90           Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.Template.Normal")
91           Записывает в TextBlockStyle значение SyntaxTextStyle.ArgumentTextStyle
92           Записывает в ParseState значение EParseState::None
98     Если (Token.Type == ISyntaxTokenizer::ETokenType::Literal || !bHasMatchedSyntax)
100       Если (ParseState == EParseState::LookingForArgument)
102         Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.Template.Argument")
103         Записывает в TextBlockStyle значение SyntaxTextStyle.ArgumentTextStyle
107     Объявляет — TSharedRef< ISlateRun > Run = FSlateTextRun::Create(RunInfo, ModelString, TextBlockStyle, ModelRange);
108     Вызывает Runs.Add(Run)
111   Вызывает LinesToAdd.Emplace(MoveTemp(ModelString), MoveTemp(Runs))
114 Вызывает TargetTextLayout.AddLines(LinesToAdd)
```

<a id="sym-151584"></a>

## FNamingTokensStringSyntaxHighlighterMarshaller::FNamingTokensStringSyntaxHighlighterMarshaller

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensStringSyntaxHighlighterMarshaller.cpp, строка 117 · function

```
FNamingTokensStringSyntaxHighlighterMarshaller::FNamingTokensStringSyntaxHighlighterMarshaller(TSharedPtr<ISyntaxTokenizer> InTokenizer,const FSyntaxTextStyle & InSyntaxTextStyle)
```

AST · строки 117–121

```
118 Инициализирует — : FSyntaxHighlighterTextLayoutMarshaller(MoveTemp(InTokenizer)) , SyntaxTextStyle(InSyntaxTextStyle)
120 Пустое тело функции.
```

<a id="sym-151585"></a>

## FNamingTokensStringSyntaxHighlighterMarshaller::FSyntaxTextStyle::FSyntaxTextStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensStringSyntaxHighlighterMarshaller.h, строка 23 · function

```
FNamingTokensStringSyntaxHighlighterMarshaller::FSyntaxTextStyle::FSyntaxTextStyle()
```

AST · строки 23–27

```
24 Инициализирует — : NormalTextStyle(GetDefaultNormalStyle()) , ArgumentTextStyle(GetDefaultArgumentStyle())
26 Пустое тело функции.
```

<a id="sym-151586"></a>

## FNamingTokensStringSyntaxHighlighterMarshaller::FSyntaxTextStyle::FSyntaxTextStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensStringSyntaxHighlighterMarshaller.h, строка 29 · function

```
FNamingTokensStringSyntaxHighlighterMarshaller::FSyntaxTextStyle::FSyntaxTextStyle(const FTextBlockStyle & InNormalTextStyle,const FTextBlockStyle & InArgumentTextStyle)
```

AST · строки 29–33

```
30 Инициализирует — : NormalTextStyle(InNormalTextStyle) , ArgumentTextStyle(InArgumentTextStyle)
32 Пустое тело функции.
```

<a id="sym-151587"></a>

## FNamingTokensStringSyntaxHighlighterMarshaller::Create

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensStringSyntaxHighlighterMarshaller.h, строка 39 · prototype

```
TSharedRef<FNamingTokensStringSyntaxHighlighterMarshaller> FNamingTokensStringSyntaxHighlighterMarshaller::Create(const FSyntaxTextStyle & InSyntaxTextStyle)
```

[Разбор связанной реализации](symbols-0152.md#sym-151580)

<a id="sym-151588"></a>

## FNamingTokensStringSyntaxHighlighterMarshaller::~FNamingTokensStringSyntaxHighlighterMarshaller

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensStringSyntaxHighlighterMarshaller.h, строка 41 · prototype

```
FNamingTokensStringSyntaxHighlighterMarshaller::~FNamingTokensStringSyntaxHighlighterMarshaller()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-151589"></a>

## FNamingTokensStringSyntaxHighlighterMarshaller::SetNormalStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensStringSyntaxHighlighterMarshaller.h, строка 44 · function

```
void FNamingTokensStringSyntaxHighlighterMarshaller::SetNormalStyle(const FTextBlockStyle & InStyle)
```

Выполняет присваивание SyntaxTextStyle.NormalTextStyle из InStyle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в SyntaxTextStyle.NormalTextStyle значение InStyle
```

<a id="sym-151590"></a>

## FNamingTokensStringSyntaxHighlighterMarshaller::SetArgumentStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensStringSyntaxHighlighterMarshaller.h, строка 50 · function

```
void FNamingTokensStringSyntaxHighlighterMarshaller::SetArgumentStyle(const FTextBlockStyle & InStyle)
```

Выполняет присваивание SyntaxTextStyle.ArgumentTextStyle из InStyle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в SyntaxTextStyle.ArgumentTextStyle значение InStyle
```

<a id="sym-151591"></a>

## FNamingTokensStringSyntaxHighlighterMarshaller::GetDefaultNormalStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensStringSyntaxHighlighterMarshaller.h, строка 56 · prototype

```
const FTextBlockStyle & FNamingTokensStringSyntaxHighlighterMarshaller::GetDefaultNormalStyle()
```

[Разбор связанной реализации](symbols-0152.md#sym-151581)

Комментарий исходника

```
Retrieve the default normal style used.
```

<a id="sym-151592"></a>

## FNamingTokensStringSyntaxHighlighterMarshaller::GetDefaultArgumentStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensStringSyntaxHighlighterMarshaller.h, строка 59 · prototype

```
const FTextBlockStyle & FNamingTokensStringSyntaxHighlighterMarshaller::GetDefaultArgumentStyle()
```

[Разбор связанной реализации](symbols-0152.md#sym-151582)

Комментарий исходника

```
Retrieve the default argument style used.
```

<a id="sym-151593"></a>

## FNamingTokensStringSyntaxHighlighterMarshaller::ParseTokens

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensStringSyntaxHighlighterMarshaller.h, строка 65 · prototype

```
void FNamingTokensStringSyntaxHighlighterMarshaller::ParseTokens(const FString & SourceString,FTextLayout & TargetTextLayout,TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines)
```

[Разбор связанной реализации](symbols-0152.md#sym-151583)

<a id="sym-151594"></a>

## FNamingTokensStringSyntaxHighlighterMarshaller::FNamingTokensStringSyntaxHighlighterMarshaller

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensStringSyntaxHighlighterMarshaller.h, строка 67 · prototype

```
FNamingTokensStringSyntaxHighlighterMarshaller::FNamingTokensStringSyntaxHighlighterMarshaller(TSharedPtr<ISyntaxTokenizer> InTokenizer,const FSyntaxTextStyle & InSyntaxTextStyle)
```

[Разбор связанной реализации](symbols-0152.md#sym-151584)

<a id="sym-151595"></a>

## FNamingTokensUIModule::StartupModule

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensUIModule.cpp, строка 5 · function

```
void FNamingTokensUIModule::StartupModule()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-151596"></a>

## FNamingTokensUIModule::ShutdownModule

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensUIModule.cpp, строка 9 · function

```
void FNamingTokensUIModule::ShutdownModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-151597"></a>

## FNamingTokensUIModule::StartupModule

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensUIModule.h, строка 10 · prototype

```
void FNamingTokensUIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151595)

<a id="sym-151598"></a>

## FNamingTokensUIModule::ShutdownModule

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/NamingTokensUIModule.h, строка 11 · prototype

```
void FNamingTokensUIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151596)

<a id="sym-151599"></a>

## SNamingTokenDataTreeView::Construct

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 13 · function

```
void SNamingTokenDataTreeView::Construct(const FArguments & InArgs,const TSharedPtr<SNamingTokenDataTreeViewWidget> & InTreeViewWidget)
```

AST · строки 13–17

```
15 Вызывает STreeView::Construct(InArgs)
16 Записывает в OwningTreeViewWidget значение InTreeViewWidget
```

<a id="sym-151600"></a>

## SNamingTokenDataTreeView::SetExpansionStateFromItems

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 19 · function

```
void SNamingTokenDataTreeView::SetExpansionStateFromItems(const TArray<FNamingTokenDataTreeItemPtr> & InTreeItems)
```

AST · строки 19–26

```
21 Перебор — for (const FNamingTokenDataTreeItemPtr& TreeItem: InTreeItems)
23   Вызывает SetItemExpansion(TreeItem, TreeItem->ShouldItemBeExpanded())
24   Вызывает SetExpansionStateFromItems(TreeItem->ChildItems)
```

<a id="sym-151601"></a>

## SNamingTokenDataTreeView::OnFocusReceived

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 28 · function

```
FReply SNamingTokenDataTreeView::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 28–33

```
30 Вызывает check(OwningTreeViewWidget.IsValid())
31 Вызывает OwningTreeViewWidget.Pin()->NotifyFocusReceived()
32 Возвращает STreeView<FNamingTokenDataTreeItemPtr>::OnFocusReceived(MyGeometry, InFocusEvent)
```

<a id="sym-151602"></a>

## SNamingTokenDataTreeViewRow::Construct

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 35 · function

```
void SNamingTokenDataTreeViewRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 35–41

```
37 Записывает в Item значение InArgs._Item
39 Объявляет — const FSuperRowType::FArguments SuperArgs;
40 Вызывает SMultiColumnTableRow::Construct(SuperArgs, InOwnerTable)
```

<a id="sym-151603"></a>

## SNamingTokenDataTreeViewRow::GenerateWidgetForColumn

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 43 · function

```
TSharedRef<SWidget> SNamingTokenDataTreeViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 43–113

```
45 Объявляет — const FNamingTokenDataTreeItemPtr ItemPtr = Item.Pin();
46 Если (ItemPtr.IsValid())
48   Если (const TSharedPtr<SNamingTokenDataTreeView> TreeViewPtr = StaticCastSharedPtr<SNamingTokenDataTreeView>(OwnerTablePtr.Pin()))
50     Объявляет — const TWeakPtr<SNamingTokenDataTreeViewWidget> TreeViewWidgetWeakPtr = TreeViewPtr->GetOwningTreeViewWidget();
51     Если (const TSharedPtr<SNamingTokenDataTreeViewWidget> TreeViewWidgetPin = TreeViewWidgetWeakPtr.Pin())
53       Объявляет — const TSharedPtr<SBorder> Border = SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder"));
56       Если (ItemPtr->NamingTokenData.IsValid() && ColumnName == SNamingTokenDataTreeViewWidget::PrimaryColumnName())
58         Объявляет — const FString FilterString = TreeViewWidgetPin->GetTokenFilterText();
59         Объявляет — const FText FilterText = ItemPtr->NamingTokenData->TokenKey.StartsWith(FilterString) ? FText::FromString(FilterString) : FText::GetEmpty();
62         Вызывает Border->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(16.f, 2.f) [ SNew(SEditableTextBox) .Style(&GetCustomEditableTextBoxStyle()) .Visibility(EVisibility::HitTestInvisible) .IsReadOnly(true) .Padding(0.f) .BackgroundColor(FLinearColor::Transparent) .ForegroundColor(FSlateColor::UseForeground()) .ReadOnlyForegroundColor(FSlateColor::UseForeground()) .Text(FText::FromString(ItemPtr->NamingTokenData->TokenKey)) .SearchText(FilterText) ])
80       Иначе
80         Если (!ItemPtr->Namespace.IsEmpty())
82           Объявляет — const FText NamespaceDisplayName = !ItemPtr->NamespaceDisplayName.IsEmpty() ? FText::Format(LOCTEXT("NamespaceDisplayName", "{0} ({1}:)"), ItemPtr->NamespaceDisplayName, FText::FromString(ItemPtr->Namespace)) : FText::FromString(ItemPtr->Namespace);
87           Вызывает Border->SetContent(SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(SExpanderArrow, SharedThis(this)) .StyleSet(&FAppStyle::Get()) .IndentAmount(5) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle("ExpandableArea.TitleFont")) .Text(NamespaceDisplayName) ])
107       Возвращает Border.ToSharedRef()
112 Возвращает SNullWidget::NullWidget
```

<a id="sym-151604"></a>

## SNamingTokenDataTreeViewRow::GetCustomEditableTextBoxStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 115 · function

```
const FEditableTextBoxStyle & SNamingTokenDataTreeViewRow::GetCustomEditableTextBoxStyle()
```

Границы Ctags · строки 115–125

```
117 Объявляет — static FEditableTextBoxStyle EditableTextBoxStyle = []() { static FEditableTextBoxStyle Style = FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox"); Style.BackgroundImageReadOnly = *FCoreStyle::Get().GetBrush("NoBorder"); return Style; }();
124 Возвращает EditableTextBoxStyle
```

<a id="sym-151605"></a>

## SNamingTokenDataTreeViewRow::GetCustomEditableTextBoxStyle::__anon6c75dec40102

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 118 · function

```
SNamingTokenDataTreeViewRow::GetCustomEditableTextBoxStyle::__anon6c75dec40102()
```

Лямбда AST · строки 118–123

```
117 Захват лямбды — []
119 Объявляет — static FEditableTextBoxStyle Style = FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox");
120 Записывает в Style.BackgroundImageReadOnly значение *FCoreStyle::Get().GetBrush("NoBorder")
122 Возвращает Style
```

<a id="sym-151606"></a>

## SNamingTokenDataTreeViewWidget::~SNamingTokenDataTreeViewWidget

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 127 · function

```
SNamingTokenDataTreeViewWidget::~SNamingTokenDataTreeViewWidget()
```

AST · строки 127–129

```
128 Пустое тело функции.
```

<a id="sym-151607"></a>

## SNamingTokenDataTreeViewWidget::Construct

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 131 · function

```
void SNamingTokenDataTreeViewWidget::Construct(const FArguments & InArgs)
```

AST · строки 131–173

```
133 Записывает в ItemSelectionChangedDelegate значение InArgs._OnSelectionChanged
134 Записывает в ItemSelectedDelegate значение InArgs._OnItemSelected
135 Записывает в OnFocusedDelegate значение InArgs._OnFocused
136 Записывает в NamespacePriority значение InArgs._NamespacePriority
138 Объявляет — TSharedPtr<SHeaderRow> HeaderRow;
141 Вызывает SAssignNew(HeaderRow, SHeaderRow)
143 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
144 Вызывает ColumnArgs.ColumnId(PrimaryColumnName())
145 Вызывает ColumnArgs.DefaultLabel(LOCTEXT("ItemLabel_HeaderText", "Primary"))
148 Вызывает HeaderRow->SetVisibility(EVisibility::Collapsed)
149 Вызывает HeaderRow->AddColumn(ColumnArgs)
152 Вызывает PopulateTreeItems(InArgs._FilterArgs)
154 Операция — ChildSlot [ SNew(SBox) .MaxDesiredHeight(250.f) .Padding(1.f) [ SAssignNew(TreeView, SNamingTokenDataTreeView, SharedThis(this)) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&FilteredRootTreeItems) .HeaderRow(HeaderRow) .OnGenerateRow(this, &SNamingTokenDataTreeViewWidget::OnGenerateRowForTree) .OnGetChildren(this, &SNamingTokenDataTreeViewWidget::OnGetChildrenForTree) .OnExpansionChanged(this, &SNamingTokenDataTreeViewWidget::OnItemExpansionChanged) .OnSelectionChanged(this, &SNamingTokenDataTreeViewWidget::OnTreeViewItemSelectionChanged) .OnMouseButtonDoubleClick(this, &SNamingTokenDataTreeViewWidget::OnTreeViewItemDoubleClicked) ] ]
172 Вызывает FilterTreeItems(FString())
```

<a id="sym-151608"></a>

## SNamingTokenDataTreeViewWidget::PopulateTreeItems

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 175 · function

```
void SNamingTokenDataTreeViewWidget::PopulateTreeItems(const FNamingTokenFilterArgs & InFilterArgs)
```

AST · строки 175–264

```
177 Вызывает RootTreeItems.Reset()
178 Если (GEngine)
180   Если (const UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>())
182     Объявляет — TArray<FString> Namespaces = NamingTokensSubsystem->GetAllNamespaces(/*bIncludePrivateNamespaces*/ true);
183     Вызывает RootTreeItems.Reserve(Namespaces.Num())
188     Если (!NamespacePriority.IsEmpty())
190       Объявляет — TMap<FString, int32> NamespaceOrder;
191       Вызывает NamespaceOrder.Reserve(NamespacePriority.Num())
192       Цикл — for (int32 Idx = 0; Idx < NamespacePriority.Num(); ++Idx)
194         Вызывает NamespaceOrder.Add(NamespacePriority[Idx], Idx)
197       Вызывает Namespaces.StableSort([&](const FString& A, const FString& B) { const int32* IndexA = NamespaceOrder.Find(A); const int32* IndexB = NamespaceOrder.Find(B); if (IndexA && IndexB) { return *IndexA < *IndexB; } if (IndexA) { return true; } // Keep the original order. return false; })
217     Объявляет — int32 TotalCount = 0;
219     Перебор — for (const FString& Namespace : Namespaces)
221       Объявляет — FNamingTokenDataTreeItemPtr NamespaceTreeItem = MakeShared<FNamingTokenDataTreeItem>();
222       Записывает в NamespaceTreeItem->Namespace значение Namespace
223       Записывает в NamespaceTreeItem->ItemIndex значение TotalCount++
224       Записывает в NamespaceTreeItem->bIsGlobal значение NamingTokensSubsystem->IsGlobalNamespaceRegistered(Namespace)
226       Если (const UNamingTokens* NamingTokens = NamingTokensSubsystem->GetNamingTokens(Namespace))
228         Объявляет — const bool bIsPrivate = NamingTokens->IsPrivateNamespace();
230         Если (bIsPrivate && !InFilterArgs.AdditionalNamespacesToInclude.Contains(Namespace))
232           Переходит к следующей итерации — continue;
235         Записывает в NamespaceTreeItem->NamespaceDisplayName значение NamingTokens->GetNamespaceDisplayName()
237         Объявляет — const TArray<FNamingTokenData> Tokens = NamingTokens->GetAllTokens();
238         Если (Tokens.Num() == 0)
241           Переходит к следующей итерации — continue;
244         Вызывает NamespaceTreeItem->ChildItems.Reserve(Tokens.Num())
246         Перебор — for (const FNamingTokenData& Token : Tokens)
248           Объявляет — FNamingTokenDataTreeItemPtr TokenTreeItem = MakeShared<FNamingTokenDataTreeItem>();
249           Записывает в TokenTreeItem->NamingTokenData значение MakeShared<FNamingTokenData>(Token)
250           Записывает в TokenTreeItem->Namespace значение Namespace
251           Записывает в TokenTreeItem->bIsGlobal значение NamespaceTreeItem->bIsGlobal
252           Записывает в TokenTreeItem->ItemIndex значение TotalCount++
253           Вызывает NamespaceTreeItem->ChildItems.Add(TokenTreeItem)
257       Если (NamespaceTreeItem->ChildItems.Num() > 0)
259         Вызывает RootTreeItems.Add(NamespaceTreeItem)
```

<a id="sym-151609"></a>

## SNamingTokenDataTreeViewWidget::PopulateTreeItems::__anon6c75dec40202

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 198 · function

```
SNamingTokenDataTreeViewWidget::PopulateTreeItems::__anon6c75dec40202(const FString& A, const FString& B)
```

Лямбда AST · строки 198–214

```
197 Захват лямбды — [&]
199 Объявляет — const int32* IndexA = NamespaceOrder.Find(A);
200 Объявляет — const int32* IndexB = NamespaceOrder.Find(B);
202 Если (IndexA && IndexB)
204   Возвращает *IndexA < *IndexB
207 Если (IndexA)
209   Возвращает true
213 Возвращает false
```

<a id="sym-151610"></a>

## SNamingTokenDataTreeViewWidget::FilterTreeItems

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 266 · function

```
void SNamingTokenDataTreeViewWidget::FilterTreeItems(const FString & InFilterText)
```

AST · строки 266–384

```
268 Объявляет — bool bSelectingNamespace = false;
269 Объявляет — FString SanitizedFilterText = InFilterText;
270 Вызывает SanitizedFilterText.RemoveSpacesInline()
271 Если (LastFilterText == SanitizedFilterText && FilteredRootTreeItems.Num() > 0)
273   Если (const FNamingTokenDataTreeItemPtr CurrentlySelectedItem = GetSelectedItem())
277     Записывает в bSelectingNamespace значение SanitizedFilterText == CurrentlySelectedItem->Namespace && CurrentlySelectedItem->IsNamespace()
280 Записывает в LastFilterText значение SanitizedFilterText
281 Объявляет — FString CompleteOrPartialNamespace = UE::NamingTokens::Utils::GetNamespaceFromTokenKey(SanitizedFilterText);
282 Объявляет — FString PartialToken = UE::NamingTokens::Utils::RemoveNamespaceFromTokenKey(SanitizedFilterText);
284 Записывает в TokenFilterText значение PartialToken
285 Записывает в NamespaceFilterText значение CompleteOrPartialNamespace
287 Объявляет — const bool bSearchNamespaceAndToken = CompleteOrPartialNamespace.IsEmpty();
288 Если (bSearchNamespaceAndToken)
292   Записывает в CompleteOrPartialNamespace значение SanitizedFilterText
293   Записывает в PartialToken значение SanitizedFilterText
297 Объявляет — const bool bExactNamespaceMatch = !bSearchNamespaceAndToken;
299 Вызывает FilteredRootTreeItems.Reset()
302 Объявляет — TTuple<int32, float> BestMatchedIndex = { 0, 0.f };
304 Объявляет — int32 TotalCount = 0;
306 Перебор — for (const FNamingTokenDataTreeItemPtr& TreeItem : RootTreeItems)
309   Объявляет — const FNamingTokenDataTreeItemPtr FilteredNamespace = MakeShared<FNamingTokenDataTreeItem>(*TreeItem);
310   Вызывает FilteredNamespace->ChildItems.Reset()
313   Объявляет — const float NamespaceMatchPercent = TreeItem->MatchesFilter(CompleteOrPartialNamespace, bExactNamespaceMatch);
314   Если (bSearchNamespaceAndToken || NamespaceMatchPercent > 0.f)
316     Объявляет — int32 IterationCount = TotalCount;
317     Записывает в FilteredNamespace->ItemIndex значение IterationCount++
319     Объявляет — TTuple<int32, float> HighestTokenIndexScore = TTuple<int32, float>(0, 0.f);
320     Перебор — for (const FNamingTokenDataTreeItemPtr& ChildItem : TreeItem->ChildItems)
323       Объявляет — const FNamingTokenDataTreeItemPtr FilteredChild = MakeShared<FNamingTokenDataTreeItem>(*ChildItem);
324       Объявляет — const float TokenMatchPercent = FilteredChild->MatchesFilter(PartialToken);
325       Если (TokenMatchPercent > 0.f || NamespaceMatchPercent > 0.f)
327         Записывает в FilteredChild->ItemIndex значение IterationCount++
328         Вызывает FilteredNamespace->ChildItems.Add(FilteredChild)
330         Если (TokenMatchPercent > HighestTokenIndexScore.Get<1>())
332           Записывает в HighestTokenIndexScore значение TTuple<int32, float>(FilteredChild->ItemIndex, TokenMatchPercent)
338     Если (NamespaceMatchPercent || FilteredNamespace->ChildItems.Num() > 0)
341       Записывает в TotalCount значение IterationCount
342       Вызывает FilteredRootTreeItems.Add(FilteredNamespace)
345       Объявляет — TTuple<int32, float> HighestOverallScore = { 0, 0.f };
347       Объявляет — bool bUsingNamespaceScore = false;
350       Если (!bExactNamespaceMatch && NamespaceMatchPercent >= HighestTokenIndexScore.Get<1>() && NamespaceMatchPercent > 0.f)
352         Записывает в HighestOverallScore значение TTuple<int32, float>(FilteredNamespace->ItemIndex, NamespaceMatchPercent)
353         Записывает в bUsingNamespaceScore значение true
355       Иначе
357         Записывает в HighestOverallScore значение HighestTokenIndexScore
361       Если (HighestOverallScore.Get<1>() > BestMatchedIndex.Get<1>() // Namespaces should take priority. || (bUsingNamespaceScore && HighestOverallScore.Get<1>() >= 0.75f && HighestOverallScore.Get<1>() >= BestMatchedIndex.Get<1>()))
365         Записывает в BestMatchedIndex значение MoveTemp(HighestOverallScore)
369     Если (bExactNamespaceMatch)
372       Выходит из ближайшего цикла или switch — break;
377 Вызывает TreeView->RequestListRefresh()
378 Вызывает TreeView->SetExpansionStateFromItems(FilteredRootTreeItems)
380 Если (FilteredRootTreeItems.Num() > 0)
382   Вызывает SetItemFromIndex(bSelectingNamespace ? 1 : BestMatchedIndex.Get<0>())
```

<a id="sym-151611"></a>

## SNamingTokenDataTreeViewWidget::ForwardKeyEventForNavigation

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 386 · function

```
bool SNamingTokenDataTreeViewWidget::ForwardKeyEventForNavigation(const FKeyEvent & InKeyEvent)
```

AST · строки 386–413

```
388 Вызывает check(TreeView.IsValid())
390 Объявляет — const FKey Key = InKeyEvent.GetKey();
391 Если (Key == EKeys::Tab || Key == EKeys::Enter)
393   Вызывает FinalizeSelection(GetSelectedItem())
394   Возвращает true
397 Объявляет — const EUINavigation Direction = FSlateApplicationBase::Get().GetNavigationDirectionFromKey(InKeyEvent);
398 Выбор ветви — switch (Direction)
400   Ветка EUINavigation::Down
401     Вызывает SetItemFromIndex(CurrentSelectionIndex + 1)
402     Возвращает true
403   Ветка EUINavigation::Up
404     Если (CurrentSelectionIndex > 0)
406       Вызывает SetItemFromIndex(CurrentSelectionIndex - 1)
408     Возвращает true
409   Ветка default
410     Выходит из ближайшего цикла или switch — break;
412 Возвращает false
```

<a id="sym-151612"></a>

## SNamingTokenDataTreeViewWidget::GetSelectedItem

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 415 · function

```
FNamingTokenDataTreeItemPtr SNamingTokenDataTreeViewWidget::GetSelectedItem() const
```

Возвращает результат GetItemFromIndex с аргументами CurrentSelectionIndex, FilteredRootTreeItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–418

```
417 Возвращает GetItemFromIndex(CurrentSelectionIndex, FilteredRootTreeItems)
```

<a id="sym-151613"></a>

## SNamingTokenDataTreeViewWidget::GetItemFromIndex

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 420 · function

```
FNamingTokenDataTreeItemPtr SNamingTokenDataTreeViewWidget::GetItemFromIndex(int32 InIndex) const
```

Возвращает результат GetItemFromIndex с аргументами InIndex, FilteredRootTreeItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–423

```
422 Возвращает GetItemFromIndex(InIndex, FilteredRootTreeItems)
```

<a id="sym-151614"></a>

## SNamingTokenDataTreeViewWidget::NotifyFocusReceived

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 425 · function

```
void SNamingTokenDataTreeViewWidget::NotifyFocusReceived()
```

Передаёт управление OnFocusedDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 425–428

```
427 Вызывает OnFocusedDelegate.ExecuteIfBound()
```

<a id="sym-151615"></a>

## SNamingTokenDataTreeViewWidget::OnFocusReceived

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 430 · function

```
FReply SNamingTokenDataTreeViewWidget::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 430–434

```
432 Вызывает NotifyFocusReceived()
433 Возвращает SCompoundWidget::OnFocusReceived(MyGeometry, InFocusEvent)
```

<a id="sym-151616"></a>

## SNamingTokenDataTreeViewWidget::GetItemFromIndex

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 436 · function

```
FNamingTokenDataTreeItemPtr SNamingTokenDataTreeViewWidget::GetItemFromIndex(int32 InIndex,const TArray<FNamingTokenDataTreeItemPtr> & InItems) const
```

AST · строки 436–457

```
438 Цикл — for (int32 Idx = 0; Idx < InItems.Num(); ++Idx)
440   Объявляет — const FNamingTokenDataTreeItemPtr& TreeItem = InItems[Idx];
441   Если (TreeItem->ItemIndex == InIndex)
443     Возвращает TreeItem
446   Если (TreeItem->ChildItems.Num() > 0)
448     Объявляет — const FNamingTokenDataTreeItemPtr& ChildItem = GetItemFromIndex(InIndex, TreeItem->ChildItems);
449     Если (ChildItem.IsValid())
451       Возвращает ChildItem
456 Возвращает nullptr
```

<a id="sym-151617"></a>

## SNamingTokenDataTreeViewWidget::SetItemFromIndex

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 459 · function

```
void SNamingTokenDataTreeViewWidget::SetItemFromIndex(int32 InIndex)
```

AST · строки 459–472

```
461 Если (const FNamingTokenDataTreeItemPtr Item = GetItemFromIndex(InIndex))
463   Вызывает ClearCurrentSelection()
465   Записывает в CurrentSelectionIndex значение InIndex
466   Вызывает TreeView->SetItemSelection(Item, true)
467   Если (!TreeView->IsItemVisible(Item))
469     Вызывает TreeView->RequestScrollIntoView(Item)
```

<a id="sym-151618"></a>

## SNamingTokenDataTreeViewWidget::ClearCurrentSelection

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 474 · function

```
void SNamingTokenDataTreeViewWidget::ClearCurrentSelection()
```

AST · строки 474–481

```
476 Если (const FNamingTokenDataTreeItemPtr CurrentSelection = GetSelectedItem())
478   Вызывает TreeView->SetItemSelection(CurrentSelection, false)
479   Записывает в CurrentSelectionIndex значение INDEX_NONE
```

<a id="sym-151619"></a>

## SNamingTokenDataTreeViewWidget::FinalizeSelection

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 483 · function

```
void SNamingTokenDataTreeViewWidget::FinalizeSelection(FNamingTokenDataTreeItemPtr SelectedItem)
```

Передаёт управление ItemSelectedDelegate.ExecuteIfBound с аргументами SelectedItem. Сам вызов записан как отдельная инструкция.

AST · строки 483–486

```
485 Вызывает ItemSelectedDelegate.ExecuteIfBound(SelectedItem)
```

<a id="sym-151620"></a>

## SNamingTokenDataTreeViewWidget::OnGenerateRowForTree

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 488 · function

```
TSharedRef<ITableRow> SNamingTokenDataTreeViewWidget::OnGenerateRowForTree(FNamingTokenDataTreeItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 488–492

```
491 Возвращает SNew(SNamingTokenDataTreeViewRow, OwnerTable).Item(Item)
```

<a id="sym-151621"></a>

## SNamingTokenDataTreeViewWidget::OnGetChildrenForTree

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 494 · function

```
void SNamingTokenDataTreeViewWidget::OnGetChildrenForTree(FNamingTokenDataTreeItemPtr InParent,TArray<FNamingTokenDataTreeItemPtr> & OutChildren)
```

Передаёт управление OutChildren.Append с аргументами InParent->ChildItems. Сам вызов записан как отдельная инструкция.

AST · строки 494–497

```
496 Вызывает OutChildren.Append(InParent->ChildItems)
```

<a id="sym-151622"></a>

## SNamingTokenDataTreeViewWidget::OnItemExpansionChanged

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 499 · function

```
void SNamingTokenDataTreeViewWidget::OnItemExpansionChanged(FNamingTokenDataTreeItemPtr TreeItem,bool bIsExpanded) const
```

AST · строки 499–502

```
500 Пустое тело функции.
```

<a id="sym-151623"></a>

## SNamingTokenDataTreeViewWidget::OnTreeViewItemSelectionChanged

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 504 · function

```
void SNamingTokenDataTreeViewWidget::OnTreeViewItemSelectionChanged(FNamingTokenDataTreeItemPtr SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 504–513

```
506 Если (SelectInfo == ESelectInfo::OnMouseClick && SelectedItem.IsValid())
508   Вызывает ClearCurrentSelection()
509   Записывает в CurrentSelectionIndex значение SelectedItem->ItemIndex
510   Вызывает FinalizeSelection(SelectedItem)
512 Вызывает ItemSelectionChangedDelegate.ExecuteIfBound(SelectedItem, SelectInfo)
```

<a id="sym-151624"></a>

## SNamingTokenDataTreeViewWidget::OnTreeViewItemDoubleClicked

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.cpp, строка 515 · function

```
void SNamingTokenDataTreeViewWidget::OnTreeViewItemDoubleClicked(FNamingTokenDataTreeItemPtr SelectedItem)
```

Передаёт управление FinalizeSelection с аргументами SelectedItem. Сам вызов записан как отдельная инструкция.

AST · строки 515–518

```
517 Вызывает FinalizeSelection(SelectedItem)
```

<a id="sym-151625"></a>

## FNamingTokenDataTreeItem::ShouldItemBeExpanded

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 35 · function

```
bool FNamingTokenDataTreeItem::ShouldItemBeExpanded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-151626"></a>

## FNamingTokenDataTreeItem::MatchesFilter

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 38 · function

```
float FNamingTokenDataTreeItem::MatchesFilter(const FString & FilterText,bool bIsExactNamespaceMatch=false) const
```

AST · строки 38–81

```
40 Если (FilterText.IsEmpty())
42   Возвращает 0.5f
45 Если (IsNamespace())
47   Если (Namespace == FilterText)
49     Возвращает 1.f
52   Если (!bIsExactNamespaceMatch && (Namespace.StartsWith(FilterText, ESearchCase::IgnoreCase) // ...Otherwise, we can check partial match and the display name. || NamespaceDisplayName.ToString().StartsWith(FilterText, ESearchCase::IgnoreCase)))
56     Возвращает 0.75f
59   Возвращает 0.f
62 Вызывает check(NamingTokenData.IsValid())
64 Если (NamingTokenData->TokenKey.Equals(FilterText, ESearchCase::CaseSensitive))
66   Возвращает 1.f
69 Если (NamingTokenData->TokenKey.Equals(FilterText, ESearchCase::IgnoreCase))
71   Возвращает 0.9f
74 Если (NamingTokenData->TokenKey.StartsWith(FilterText, ESearchCase::IgnoreCase) || NamingTokenData->DisplayName.ToString().StartsWith(FilterText, ESearchCase::IgnoreCase))
77   Возвращает 0.75f
80 Возвращает 0.f
```

<a id="sym-151627"></a>

## FNamingTokenDataTreeItem::IsNamespace

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 84 · function

```
bool FNamingTokenDataTreeItem::IsNamespace() const
```

AST · строки 84–87

```
86 Возвращает !NamingTokenData.IsValid()
```

<a id="sym-151628"></a>

## FNamingTokenDataTreeItem::ToString

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 90 · function

```
FString FNamingTokenDataTreeItem::ToString(bool bFullyQualified) const
```

AST · строки 90–99

```
92 Если (NamingTokenData.IsValid())
94   Возвращает bFullyQualified ? UE::NamingTokens::Utils::CombineNamespaceAndTokenKey(Namespace, NamingTokenData->TokenKey) : NamingTokenData->TokenKey
98 Возвращает Namespace
```

<a id="sym-151629"></a>

## FNamingTokenDataTreeItem::operator ==

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 101 · function

```
bool FNamingTokenDataTreeItem::operator ==(const FNamingTokenDataTreeItem & Other) const
```

AST · строки 101–104

```
103 Возвращает NamingTokenData == Other.NamingTokenData && Namespace == Other.Namespace
```

<a id="sym-151630"></a>

## SNamingTokenDataTreeView::Construct

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 115 · prototype

```
void SNamingTokenDataTreeView::Construct(const FArguments & InArgs,const TSharedPtr<class SNamingTokenDataTreeViewWidget> & InTreeViewWidget)
```

[Разбор связанной реализации](symbols-0152.md#sym-151599)

<a id="sym-151631"></a>

## SNamingTokenDataTreeView::SetExpansionStateFromItems

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 118 · prototype

```
void SNamingTokenDataTreeView::SetExpansionStateFromItems(const TArray<FNamingTokenDataTreeItemPtr> & InTreeItems)
```

[Разбор связанной реализации](symbols-0152.md#sym-151600)

Комментарий исходника

```
Recursively set expansion state of tree view to match items.
```

<a id="sym-151632"></a>

## SNamingTokenDataTreeView::GetOwningTreeViewWidget

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 121 · function

```
const TWeakPtr<SNamingTokenDataTreeViewWidget> & SNamingTokenDataTreeView::GetOwningTreeViewWidget() const
```

Границы Ctags · строки 121–121

```
121 Возвращает OwningTreeViewWidget
```

<a id="sym-151633"></a>

## SNamingTokenDataTreeView::HasKeyboardFocus

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 124 · function

```
bool SNamingTokenDataTreeView::HasKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–124

```
124 Возвращает false
```

<a id="sym-151634"></a>

## SNamingTokenDataTreeView::OnFocusReceived

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 125 · prototype

```
FReply SNamingTokenDataTreeView::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0152.md#sym-151601)

<a id="sym-151635"></a>

## SNamingTokenDataTreeViewRow::SLATE_BEGIN_ARGS

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 138 · function

```
SNamingTokenDataTreeViewRow::SLATE_BEGIN_ARGS(SNamingTokenDataTreeViewRow)
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-151636"></a>

## SNamingTokenDataTreeViewRow::SLATE_ARGUMENT

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 141 · prototype

```
SNamingTokenDataTreeViewRow::SLATE_ARGUMENT(FNamingTokenDataTreeItemPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The list item for this row.
```

<a id="sym-151637"></a>

## SNamingTokenDataTreeViewRow::GenerateWidgetForColumn

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 147 · prototype

```
TSharedRef<SWidget> SNamingTokenDataTreeViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0152.md#sym-151603)

Комментарий исходника

```
~Begin SMultiColumnTableRow interface
```

<a id="sym-151638"></a>

## SNamingTokenDataTreeViewRow::GetCustomEditableTextBoxStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 151 · prototype

```
const FEditableTextBoxStyle & SNamingTokenDataTreeViewRow::GetCustomEditableTextBoxStyle()
```

[Разбор связанной реализации](symbols-0152.md#sym-151604)

<a id="sym-151639"></a>

## SNamingTokenDataTreeViewWidget::DECLARE_DELEGATE_OneParam

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 165 · prototype

```
SNamingTokenDataTreeViewWidget::DECLARE_DELEGATE_OneParam(FOnItemSelected,FNamingTokenDataTreeItemPtr)
```

Явное объявление · строки 165–165

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemSelected,FNamingTokenDataTreeItemPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-151640"></a>

## SNamingTokenDataTreeViewWidget::SLATE_BEGIN_ARGS

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 168 · function

```
SNamingTokenDataTreeViewWidget::SLATE_BEGIN_ARGS(SNamingTokenDataTreeViewWidget)
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-151641"></a>

## SNamingTokenDataTreeViewWidget::SLATE_EVENT

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 170 · prototype

```
SNamingTokenDataTreeViewWidget::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
If a selection is changed, such as arrow keys or a single click.
```

<a id="sym-151642"></a>

## SNamingTokenDataTreeViewWidget::Construct

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 183 · prototype

```
void SNamingTokenDataTreeViewWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0152.md#sym-151607)

<a id="sym-151643"></a>

## SNamingTokenDataTreeViewWidget::PopulateTreeItems

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 186 · prototype

```
void SNamingTokenDataTreeViewWidget::PopulateTreeItems(const FNamingTokenFilterArgs & InFilterArgs)
```

[Разбор связанной реализации](symbols-0152.md#sym-151608)

Комментарий исходника

```
Populate all possible tree items
```

<a id="sym-151644"></a>

## SNamingTokenDataTreeViewWidget::FilterTreeItems

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 189 · prototype

```
void SNamingTokenDataTreeViewWidget::FilterTreeItems(const FString & InFilterText)
```

[Разбор связанной реализации](symbols-0152.md#sym-151610)

Комментарий исходника

```
Filter down to specific tokens and namespaces.
```

<a id="sym-151645"></a>

## SNamingTokenDataTreeViewWidget::ForwardKeyEventForNavigation

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 195 · prototype

```
bool SNamingTokenDataTreeViewWidget::ForwardKeyEventForNavigation(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0152.md#sym-151611)

Комментарий исходника

```
Provide a key event from the user to determine a navigation path, highlighting an item.
@return True if the key event contained a recognized navigation key.
```

<a id="sym-151646"></a>

## SNamingTokenDataTreeViewWidget::GetSelectedItem

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 198 · prototype

```
FNamingTokenDataTreeItemPtr SNamingTokenDataTreeViewWidget::GetSelectedItem() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151612)

Комментарий исходника

```
Retrieve the currently selected item.
```

<a id="sym-151647"></a>

## SNamingTokenDataTreeViewWidget::GetItemFromIndex

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 201 · prototype

```
FNamingTokenDataTreeItemPtr SNamingTokenDataTreeViewWidget::GetItemFromIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151613)

Комментарий исходника

```
Retrieve an item given its absolute index.
```

<a id="sym-151648"></a>

## SNamingTokenDataTreeViewWidget::GetTokenFilterText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 204 · function

```
const FString & SNamingTokenDataTreeViewWidget::GetTokenFilterText() const
```

Границы Ctags · строки 204–204

```
204 Возвращает TokenFilterText
```

<a id="sym-151649"></a>

## SNamingTokenDataTreeViewWidget::GetNamespaceFilterText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 207 · function

```
const FString & SNamingTokenDataTreeViewWidget::GetNamespaceFilterText() const
```

Границы Ctags · строки 207–207

```
207 Возвращает NamespaceFilterText
```

<a id="sym-151650"></a>

## SNamingTokenDataTreeViewWidget::NotifyFocusReceived

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 210 · prototype

```
void SNamingTokenDataTreeViewWidget::NotifyFocusReceived()
```

[Разбор связанной реализации](symbols-0152.md#sym-151614)

Комментарий исходника

```
Informs us we're receiving focus, such as from a child of the treeview.
```

<a id="sym-151651"></a>

## SNamingTokenDataTreeViewWidget::OnFocusReceived

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 213 · prototype

```
FReply SNamingTokenDataTreeViewWidget::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0152.md#sym-151615)

Комментарий исходника

```
~Begin SCompoundWidget
```

<a id="sym-151652"></a>

## SNamingTokenDataTreeViewWidget::GetItemFromIndex

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 218 · prototype

```
FNamingTokenDataTreeItemPtr SNamingTokenDataTreeViewWidget::GetItemFromIndex(int32 InIndex,const TArray<FNamingTokenDataTreeItemPtr> & InItems) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151616)

Комментарий исходника

```
Find an item given its index.
```

<a id="sym-151653"></a>

## SNamingTokenDataTreeViewWidget::SetItemFromIndex

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 221 · prototype

```
void SNamingTokenDataTreeViewWidget::SetItemFromIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-0152.md#sym-151617)

Комментарий исходника

```
Set the currently selected item given an absolute index.
```

<a id="sym-151654"></a>

## SNamingTokenDataTreeViewWidget::ClearCurrentSelection

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 224 · prototype

```
void SNamingTokenDataTreeViewWidget::ClearCurrentSelection()
```

[Разбор связанной реализации](symbols-0152.md#sym-151618)

Комментарий исходника

```
Clears the currently selected item.
```

<a id="sym-151655"></a>

## SNamingTokenDataTreeViewWidget::FinalizeSelection

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 227 · prototype

```
void SNamingTokenDataTreeViewWidget::FinalizeSelection(FNamingTokenDataTreeItemPtr SelectedItem)
```

[Разбор связанной реализации](symbols-0152.md#sym-151619)

Комментарий исходника

```
Officially complete and report the selection. Called from tab or double-click.
```

<a id="sym-151656"></a>

## SNamingTokenDataTreeViewWidget::PrimaryColumnName

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 230 · function

```
FName SNamingTokenDataTreeViewWidget::PrimaryColumnName()
```

AST · строки 230–230

```
230 Возвращает "Primary"
```

<a id="sym-151657"></a>

## SNamingTokenDataTreeViewWidget::OnGenerateRowForTree

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 234 · prototype

```
TSharedRef<ITableRow> SNamingTokenDataTreeViewWidget::OnGenerateRowForTree(FNamingTokenDataTreeItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0152.md#sym-151620)

Комментарий исходника

```
Called by STreeView for each row being generated.
```

<a id="sym-151658"></a>

## SNamingTokenDataTreeViewWidget::OnGetChildrenForTree

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 237 · prototype

```
void SNamingTokenDataTreeViewWidget::OnGetChildrenForTree(FNamingTokenDataTreeItemPtr InParent,TArray<FNamingTokenDataTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0152.md#sym-151621)

Комментарий исходника

```
Called by STreeView to get child items for the specified parent item.
```

<a id="sym-151659"></a>

## SNamingTokenDataTreeViewWidget::OnItemExpansionChanged

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 240 · prototype

```
void SNamingTokenDataTreeViewWidget::OnItemExpansionChanged(FNamingTokenDataTreeItemPtr TreeItem,bool bIsExpanded) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151622)

Комментарий исходника

```
Called when an item in the tree has been collapsed or expanded.
```

<a id="sym-151660"></a>

## SNamingTokenDataTreeViewWidget::OnTreeViewItemSelectionChanged

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 243 · prototype

```
void SNamingTokenDataTreeViewWidget::OnTreeViewItemSelectionChanged(FNamingTokenDataTreeItemPtr SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0152.md#sym-151623)

Комментарий исходника

```
Called when the tree view changes selection.
```

<a id="sym-151661"></a>

## SNamingTokenDataTreeViewWidget::OnTreeViewItemDoubleClicked

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensDataTreeView.h, строка 246 · prototype

```
void SNamingTokenDataTreeViewWidget::OnTreeViewItemDoubleClicked(FNamingTokenDataTreeItemPtr SelectedItem)
```

[Разбор связанной реализации](symbols-0152.md#sym-151624)

Комментарий исходника

```
Called when an item in the tree view is double-clicked.
```

<a id="sym-151662"></a>

## SNamingTokensEditableTextBox::Construct

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 28 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SNamingTokensEditableTextBox::Construct(const FArguments & InArgs)
```

AST · строки 28–231

```
30 Если (InArgs._Style == nullptr)
32   Вызывает SetNormalStyle(&FAppStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox"))
34 Иначе
36   Вызывает SetNormalStyle(InArgs._Style)
39 Если (InArgs._ArgumentStyle != nullptr)
41   Вызывает SetArgumentStyle(InArgs._ArgumentStyle)
44 Записывает в Marshaller значение FNamingTokensStringSyntaxHighlighterMarshaller::Create( FNamingTokensStringSyntaxHighlighterMarshaller::FSyntaxTextStyle(TextBoxStyle->TextStyle, InArgs._ArgumentStyle ? *InArgs._ArgumentStyle : FNamingTokensStringSyntaxHighlighterMarshaller::GetDefaultArgumentStyle()))
49 Объявляет — static const FVector2D ScrollBarThickness(9.0f, 9.0f);
50 Объявляет — static const FMargin ErrorWidgetPadding(3, 0);
52 Записывает в TokenizedText значение InArgs._Text
53 Записывает в ResolvedText значение InArgs._ResolvedText
54 Записывает в ValidArguments значение InArgs._ValidArguments
56 Записывает в OnValidateTokenizedText значение InArgs._OnValidateTokenizedText
57 Записывает в OnValidateResolvedText значение InArgs._OnValidateResolvedText
58 Записывает в OnTokenizedTextChanged значение InArgs._OnTextChanged
59 Записывает в OnTokenizedTextCommitted значение InArgs._OnTextCommitted
60 Записывает в OnPreEvaluateTokens значение InArgs._OnPreEvaluateNamingTokens
61 Записывает в OnTokenizedTextEvaluated значение InArgs._OnTokenizedTextEvaluated
63 Записывает в ShouldEvaluateTokens значение InArgs._ShouldEvaluateTokens
64 Записывает в EvaluationFrequency значение InArgs._EvaluationFrequency
65 Записывает в CanDisplayResolvedText значение InArgs._CanDisplayResolvedText
67 Записывает в DisplayTokenIcon значение InArgs._DisplayTokenIcon
68 Записывает в DisplayErrorMessage значение InArgs._DisplayErrorMessage
69 Записывает в DisplayBorderImage значение InArgs._DisplayBorderImage
70 Записывает в TextBoxPaddingOverride значение InArgs._TextBoxPadding
72 Записывает в bSupportInlineEdit значение InArgs._SupportInlineEdit
73 Записывает в bEnableSuggestionDropdown значение InArgs._EnableSuggestionDropdown
74 Записывает в bFullyQualifyGlobalTokenSuggestions значение InArgs._FullyQualifyGlobalTokenSuggestions
75 Записывает в bFullyQualifyFilteredNamespaces значение InArgs._FullyQualifyFilteredNamespaces
76 Записывает в bShowUnknownTokenWarning значение InArgs._ShowUnknownTokenWarning
77 Записывает в bShowUnsetTokenWarning значение InArgs._ShowUnsetTokenWarning
78 Вызывает SetNamespaceSuggestionPriority(InArgs._NamespaceSuggestionPriority)
80 Вызывает SetFilterArgs(InArgs._FilterArgs)
81 Вызывает SetContexts(InArgs._Contexts)
83 Записывает в ErrorReporting значение SNew(SPopupErrorText)
84 Вызывает ErrorReporting->SetError(FText::GetEmpty())
87 Если (EvaluationFrequency.Get() > 0.0f)
89   Вызывает RegisterActiveTimer(EvaluationFrequency.Get(), FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) -> EActiveTimerReturnType { EvaluateNamingTokens(); return EActiveTimerReturnType::Continue; }))
96 Записывает в BoundText значение MakeAttributeSP(this, &SNamingTokensEditableTextBox::GetText)
98 Объявляет — const FMargin TextBoxPadding = TextBoxPaddingOverride.IsSet() ? TextBoxPaddingOverride.Get() : TextBoxStyle->Padding;
100 Операция — ChildSlot [ SNew(SBorder) .BorderImage(this, &SNamingTokensEditableTextBox::GetBorderImage) .BorderBackgroundColor(this, &SNamingTokensEditableTextBox::GetBorderBackgroundColor) .ForegroundColor(this, &SMultiLineEditableTextBox::GetForegroundColor) .Padding(0) [ SAssignNew(Box, SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoWidth() .Padding(4, 0, 0, 0) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.TokenTextBox")) .Visibility_Lambda([this]() { return DisplayTokenIcon.Get(false) ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillWidth(1.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(TextBoxPadding) .FillHeight(1.0f) [ SAssignNew(DropdownAnchor, SMenuAnchor) .Method(EPopupMethod::UseCurrentWindow) .Placement(MenuPlacement_ComboBox) // The drop down filter menu. .OnGetMenuContent(this, &SNamingTokensEditableTextBox::OnGetDropdownContent) // False to prevent the menu from being dismissed by the application. Otherwise, it gets dismissed // when the user clicks on the dropdown, because we send a keyboard focus event back to the text widget. .UseApplicationMenuStack(false) .Visibility(EVisibility::Visible) .Content() [ SAssignNew(EditableText, SMultiLineEditableText) .Text(BoundText) .TextStyle(&TextBoxStyle->TextStyle) .Marshaller(Marshaller) .AllowMultiLine(InArgs._AllowMultiLine) .IsReadOnly(InArgs._IsReadOnly) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Margin(0.0f) .OnTextChanged(this, &SNamingTokensEditableTextBox::OnEditableTextChanged) .OnTextCommitted(this, &SNamingTokensEditableTextBox::OnEditableTextCommitted) .OnKeyDownHandler(this, &SNamingTokensEditableTextBox::OnEditableTextKeyDown) .OnKeyCharHandler(this, &SNamingTokensEditableTextBox::OnEditableTextKeyChar) .OnCursorMoved(this, &SNamingTokensEditableTextBox::OnEditableTextCursorMoved) ] ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(HScrollBarBox, SBox) .Padding(TextBoxStyle->HScrollBarPadding) [ SAssignNew(HScrollBar, SScrollBar) .Style(&TextBoxStyle->ScrollBarStyle) .Orientation(Orient_Horizontal) .Thickness(ScrollBarThickness) ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(VScrollBarBox, SBox) .Padding(TextBoxStyle->VScrollBarPadding) [ SAssignNew(VScrollBar, SScrollBar) .Style(&TextBoxStyle->ScrollBarStyle) .Orientation(Orient_Vertical) .Thickness(ScrollBarThickness) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4, 0, 0, 0)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Warning")) .ColorAndOpacity(FStyleColors::Warning) .Visibility_Lambda([this]() { return (!UnknownTokenKeys.IsEmpty() || !UnsetTokenKeys.IsEmpty()) ? EVisibility::Visible : EVisibility::Collapsed; }) .ToolTipText(this, &SNamingTokensEditableTextBox::GetUnresolvedTokenWarningTooltip) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(ErrorWidgetPadding) [ SNew(SBox) .Visibility_Lambda([this]() { return DisplayErrorMessage.Get(false) ? EVisibility::Visible : EVisibility::Collapsed; }) [ ErrorReporting->AsWidget() ] ] ] ]
222 Если (bSupportInlineEdit)
224   Вызывает SetVisibility(EVisibility::HitTestInvisible)
228 Объявляет — const FText InitialText = TokenizedText.Get();
229 Вызывает ValidateTokenizedText(InitialText)
230 Вызывает EvaluateNamingTokens()
```

<a id="sym-151663"></a>

## SNamingTokensEditableTextBox::Construct::__anon49f0dce70102

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 90 · function

```
EActiveTimerReturnType SNamingTokensEditableTextBox::Construct::__anon49f0dce70102(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 90–93

```
89 Захват лямбды — [this]
91 Вызывает EvaluateNamingTokens()
92 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-151664"></a>

## SNamingTokensEditableTextBox::Construct::__anon49f0dce70202

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 119 · function

```
SNamingTokensEditableTextBox::Construct::__anon49f0dce70202()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [this]
120 Возвращает DisplayTokenIcon.Get(false) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-151665"></a>

## SNamingTokensEditableTextBox::Construct::__anon49f0dce70302

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 200 · function

```
SNamingTokensEditableTextBox::Construct::__anon49f0dce70302()
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [this]
201 Возвращает (!UnknownTokenKeys.IsEmpty() || !UnsetTokenKeys.IsEmpty()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-151666"></a>

## SNamingTokensEditableTextBox::Construct::__anon49f0dce70402

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 212 · function

```
SNamingTokensEditableTextBox::Construct::__anon49f0dce70402()
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [this]
213 Возвращает DisplayErrorMessage.Get(false) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-151667"></a>

## SNamingTokensEditableTextBox::SetTokenizedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 233 · function

```
void SNamingTokensEditableTextBox::SetTokenizedText(const FText & InText)
```

AST · строки 233–237

```
235 Вызывает TokenizedText.Set(InText)
236 Вызывает EvaluateNamingTokens()
```

<a id="sym-151668"></a>

## SNamingTokensEditableTextBox::GetResolvedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 239 · function

```
const FText & SNamingTokensEditableTextBox::GetResolvedText() const
```

Возвращает результат ResolvedText.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 239–242

```
241 Возвращает ResolvedText.Get()
```

<a id="sym-151669"></a>

## SNamingTokensEditableTextBox::GetTokenizedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 244 · function

```
const FText & SNamingTokensEditableTextBox::GetTokenizedText() const
```

Возвращает результат TokenizedText.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 244–247

```
246 Возвращает TokenizedText.Get()
```

<a id="sym-151670"></a>

## SNamingTokensEditableTextBox::SetNormalStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 249 · function

```
void SNamingTokensEditableTextBox::SetNormalStyle(const FEditableTextBoxStyle * InStyle)
```

AST · строки 249–273

```
251 Если (InStyle)
253   Записывает в TextBoxStyle значение InStyle
255 Иначе
257   Объявляет — FArguments Defaults;
258   Записывает в TextBoxStyle значение Defaults._Style
261 Вызывает check(TextBoxStyle)
263 Если (EditableText.IsValid())
265   Вызывает EditableText->SetTextStyle(&TextBoxStyle->TextStyle)
268 Если (Marshaller.IsValid())
270   Вызывает Marshaller->SetNormalStyle(TextBoxStyle->TextStyle)
271   Вызывает Marshaller->MakeDirty()
```

<a id="sym-151671"></a>

## SNamingTokensEditableTextBox::SetArgumentStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 275 · function

```
void SNamingTokensEditableTextBox::SetArgumentStyle(const FTextBlockStyle * InArgumentStyle)
```

AST · строки 275–284

```
277 Записывает в ArgumentStyle значение InArgumentStyle
279 Если (Marshaller.IsValid() && InArgumentStyle)
281   Вызывает Marshaller->SetArgumentStyle(*InArgumentStyle)
282   Вызывает Marshaller->MakeDirty()
```

<a id="sym-151672"></a>

## SNamingTokensEditableTextBox::SetSupportInlineEdit

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 286 · function

```
void SNamingTokensEditableTextBox::SetSupportInlineEdit(bool bInSupportInlineEdit)
```

Выполняет присваивание bSupportInlineEdit из bInSupportInlineEdit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 286–289

```
288 Записывает в bSupportInlineEdit значение bInSupportInlineEdit
```

<a id="sym-151673"></a>

## SNamingTokensEditableTextBox::SetEnableSuggestionDropdown

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 291 · function

```
void SNamingTokensEditableTextBox::SetEnableSuggestionDropdown(bool bInEnableSuggestionDropdown)
```

Выполняет присваивание bEnableSuggestionDropdown из bInEnableSuggestionDropdown. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 291–294

```
293 Записывает в bEnableSuggestionDropdown значение bInEnableSuggestionDropdown
```

<a id="sym-151674"></a>

## SNamingTokensEditableTextBox::SetFilterArgs

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 296 · function

```
void SNamingTokensEditableTextBox::SetFilterArgs(const FNamingTokenFilterArgs & InFilterArgs)
```

Выполняет присваивание NamingTokenFilterArgs из InFilterArgs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 296–299

```
298 Записывает в NamingTokenFilterArgs значение InFilterArgs
```

<a id="sym-151675"></a>

## SNamingTokensEditableTextBox::SetFullyQualifyFilteredNamespaces

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 301 · function

```
void SNamingTokensEditableTextBox::SetFullyQualifyFilteredNamespaces(bool bNewValue)
```

Выполняет присваивание bFullyQualifyFilteredNamespaces из bNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–304

```
303 Записывает в bFullyQualifyFilteredNamespaces значение bNewValue
```

<a id="sym-151676"></a>

## SNamingTokensEditableTextBox::SetNamespaceSuggestionPriority

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 306 · function

```
void SNamingTokensEditableTextBox::SetNamespaceSuggestionPriority(const TArray<FString> & InNamespaces)
```

Выполняет присваивание NamespaceSuggestionPriority из InNamespaces. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–309

```
308 Записывает в NamespaceSuggestionPriority значение InNamespaces
```

<a id="sym-151677"></a>

## SNamingTokensEditableTextBox::SetContexts

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 311 · function

```
void SNamingTokensEditableTextBox::SetContexts(const TArray<UObject * > & InContexts)
```

Выполняет присваивание NamingTokenContexts из InContexts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 311–314

```
313 Записывает в NamingTokenContexts значение InContexts
```

<a id="sym-151678"></a>

## SNamingTokensEditableTextBox::SetShowUnknownTokenWarning

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 316 · function

```
void SNamingTokensEditableTextBox::SetShowUnknownTokenWarning(bool bNewValue)
```

AST · строки 316–328

```
318 Если (bShowUnknownTokenWarning != bNewValue)
320   Записывает в bShowUnknownTokenWarning значение bNewValue
322   Если (!bShowUnknownTokenWarning)
324     Вызывает UnknownTokenKeys.Reset()
326   Вызывает EvaluateNamingTokens()
```

<a id="sym-151679"></a>

## SNamingTokensEditableTextBox::SetShowUnsetTokenWarning

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 330 · function

```
void SNamingTokensEditableTextBox::SetShowUnsetTokenWarning(bool bNewValue)
```

AST · строки 330–341

```
332 Если (bShowUnsetTokenWarning != bNewValue)
334   Записывает в bShowUnsetTokenWarning значение bNewValue
335   Если (!bShowUnsetTokenWarning)
337     Вызывает UnsetTokenKeys.Reset()
339   Вызывает EvaluateNamingTokens()
```

<a id="sym-151680"></a>

## SNamingTokensEditableTextBox::EvaluateNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 343 · function

```
void SNamingTokensEditableTextBox::EvaluateNamingTokens()
```

AST · строки 343–394

```
345 Если (ShouldEvaluateTokens.Get() && !ResolvedText.IsBound())
347   Вызывает OnPreEvaluateTokens.ExecuteIfBound()
349   Объявляет — UNamingTokensEngineSubsystem* TokenSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>();
350   Объявляет — const FNamingTokenResultData EvaluationData = TokenSubsystem->EvaluateTokenText(TokenizedText.Get(), NamingTokenFilterArgs, NamingTokenContexts);
353   Вызывает ResolvedText.Set(EvaluationData.EvaluatedText)
357   Если (bShowUnknownTokenWarning || bShowUnsetTokenWarning)
359     Вызывает UnknownTokenKeys.Reset()
360     Вызывает UnsetTokenKeys.Reset()
362     Перебор — for (const FNamingTokenValueData& TokenValue : EvaluationData.TokenValues)
364       Если (!TokenValue.bWasEvaluated)
366         Если (bShowUnknownTokenWarning)
368           Вызывает UnknownTokenKeys.AddUnique(TokenValue.TokenKey)
371       Иначе
371         Если (TokenValue.TokenValue.IsEmpty())
373           Если (bShowUnsetTokenWarning)
375             Вызывает UnsetTokenKeys.AddUnique(TokenValue.TokenKey)
381   Если (OnValidateResolvedText.IsBound())
383     Объявляет — FText ErrorMessage;
384     Объявляет — const bool bIsValid = OnValidateResolvedText.Execute(ResolvedText.Get(), ErrorMessage);
386     Если (!HasKeyboardFocus())
388       Вызывает SetError(bIsValid ? FText::GetEmpty() : ErrorMessage)
392   Вызывает OnTokenizedTextEvaluated.ExecuteIfBound(ResolvedText.Get())
```

<a id="sym-151681"></a>

## SNamingTokensEditableTextBox::GetUnresolvedTokenWarningTooltip

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 396 · function

```
FText SNamingTokensEditableTextBox::GetUnresolvedTokenWarningTooltip() const
```

AST · строки 396–432

```
398 Если (UnknownTokenKeys.IsEmpty() && UnsetTokenKeys.IsEmpty())
400   Возвращает FText::GetEmpty()
404 Объявляет — TArray<FText> Sections;
406 Объявляет — auto WrapAndJoinKeys = [](const TArray<FString>& Keys) { TArray<FString> Wrapped; Wrapped.Reserve(Keys.Num()); for (const FString& Key : Keys) { Wrapped.Add(FString::Printf(TEXT("{%s}"), *Key)); } return FString::Join(Wrapped, TEXT(", ")); };
417 Если (!UnknownTokenKeys.IsEmpty())
419   Вызывает Sections.Add(FText::Format( LOCTEXT("UnknownTokenKeysWarning", "The following tokens are not recognized. Check the spelling and/or namespace, or consider removing:\n    {0}"), FText::FromString(WrapAndJoinKeys(UnknownTokenKeys))))
424 Если (!UnsetTokenKeys.IsEmpty())
426   Вызывает Sections.Add(FText::Format( LOCTEXT("UnsetTokenKeysWarning", "The following tokens are recognized but currently evaluate to an empty value. Set the value, or consider removing:\n    {0}"), FText::FromString(WrapAndJoinKeys(UnsetTokenKeys))))
431 Возвращает FText::Join(FText::FromString(TEXT("\n\n")), Sections)
```

<a id="sym-151682"></a>

## SNamingTokensEditableTextBox::GetUnresolvedTokenWarningTooltip::__anon49f0dce70502

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 407 · function

```
SNamingTokensEditableTextBox::GetUnresolvedTokenWarningTooltip::__anon49f0dce70502(const TArray<FString>& Keys)
```

Лямбда AST · строки 407–415

```
406 Захват лямбды — []
408 Объявляет — TArray<FString> Wrapped;
409 Вызывает Wrapped.Reserve(Keys.Num())
410 Перебор — for (const FString& Key : Keys)
412   Вызывает Wrapped.Add(FString::Printf(TEXT("{%s}"), *Key))
414 Возвращает FString::Join(Wrapped, TEXT(", "))
```

<a id="sym-151683"></a>

## SNamingTokensEditableTextBox::GetText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 434 · function

```
FText SNamingTokensEditableTextBox::GetText() const
```

AST · строки 434–451

```
436 Если (HasKeyboardFocus())
438   Возвращает TokenizedText.Get()
440 Иначе
442   Если (ResolvedText.IsSet() && CanDisplayResolvedText.Get(true))
444     Возвращает ResolvedText.Get()
446   Иначе
448     Возвращает TokenizedText.Get()
```

<a id="sym-151684"></a>

## SNamingTokensEditableTextBox::GetBorderImage

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 453 · function

```
const FSlateBrush * SNamingTokensEditableTextBox::GetBorderImage() const
```

AST · строки 453–479

```
455 Вызывает check(TextBoxStyle)
456 Вызывает check(EditableText.IsValid())
458 Если (DisplayBorderImage.IsSet() && !DisplayBorderImage.Get())
460   Возвращает nullptr
463 Если (EditableText->IsTextReadOnly())
465   Возвращает &TextBoxStyle->BackgroundImageReadOnly
467 Иначе
467   Если (EditableText->HasKeyboardFocus())
469     Возвращает &TextBoxStyle->BackgroundImageFocused
471   Иначе
471     Если (EditableText->IsHovered())
473       Возвращает &TextBoxStyle->BackgroundImageHovered
475     Иначе
477       Возвращает &TextBoxStyle->BackgroundImageNormal
```

<a id="sym-151685"></a>

## SNamingTokensEditableTextBox::GetBorderBackgroundColor

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 481 · function

```
FSlateColor SNamingTokensEditableTextBox::GetBorderBackgroundColor() const
```

AST · строки 481–485

```
483 Вызывает check(TextBoxStyle)
484 Возвращает TextBoxStyle->BackgroundColor
```

<a id="sym-151686"></a>

## SNamingTokensEditableTextBox::GetForegroundColor

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 487 · function

```
FSlateColor SNamingTokensEditableTextBox::GetForegroundColor() const
```

AST · строки 487–494

```
489 Вызывает check(TextBoxStyle)
491 Возвращает HasKeyboardFocus() ? TextBoxStyle->FocusedForegroundColor : TextBoxStyle->ForegroundColor
```

<a id="sym-151687"></a>

## SNamingTokensEditableTextBox::SetError

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 496 · function

```
void SNamingTokensEditableTextBox::SetError(const FText & InError) const
```

Передаёт управление ErrorReporting->SetError с аргументами InError. Сам вызов записан как отдельная инструкция.

AST · строки 496–499

```
498 Вызывает ErrorReporting->SetError(InError)
```

<a id="sym-151688"></a>

## SNamingTokensEditableTextBox::SupportsKeyboardFocus

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 501 · function

```
bool SNamingTokensEditableTextBox::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 501–504

```
503 Возвращает true
```

<a id="sym-151689"></a>

## SNamingTokensEditableTextBox::HasKeyboardFocus

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 506 · function

```
bool SNamingTokensEditableTextBox::HasKeyboardFocus() const
```

AST · строки 506–510

```
509 Возвращает SCompoundWidget::HasKeyboardFocus() || EditableText->HasKeyboardFocus() || (DropdownAnchor.IsValid() && DropdownAnchor->IsOpen())
```

<a id="sym-151690"></a>

## SNamingTokensEditableTextBox::OnFocusReceived

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 512 · function

```
FReply SNamingTokensEditableTextBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 512–522

```
514 Объявляет — FReply Reply = FReply::Handled();
515 Если (InFocusEvent.GetCause() != EFocusCause::Cleared)
518   Вызывает Reply.SetUserFocus(EditableText.ToSharedRef(), InFocusEvent.GetCause())
521 Возвращает Reply
```

<a id="sym-151691"></a>

## SNamingTokensEditableTextBox::OnFocusChanging

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 524 · function

```
void SNamingTokensEditableTextBox::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 524–532

```
528 Если (FilterWidget.IsValid() && !NewWidgetPath.ContainsWidget(this) && !NewWidgetPath.ContainsWidget(FilterWidget.Get()))
530   Вызывает CloseSuggestionDropdown()
```

<a id="sym-151692"></a>

## SNamingTokensEditableTextBox::OnKeyDown

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 534 · function

```
FReply SNamingTokensEditableTextBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 534–545

```
536 Если (InKeyEvent.GetKey() == EKeys::Escape && EditableText->HasKeyboardFocus())
539   Возвращает FReply::Handled().SetUserFocus(SharedThis(this), EFocusCause::Cleared)
544 Возвращает FReply::Unhandled()
```

<a id="sym-151693"></a>

## SNamingTokensEditableTextBox::EnterEditingMode

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 547 · function

```
void SNamingTokensEditableTextBox::EnterEditingMode()
```

AST · строки 547–558

```
549 Если (bSupportInlineEdit && !EditableText->IsTextReadOnly())
551   Вызывает FSlateApplication::Get().SetKeyboardFocus(EditableText.ToSharedRef())
552   Вызывает EditableText->SelectAllText()
554   Вызывает SetVisibility(EVisibility::Visible)
555   Записывает в DisplayTokenIcon значение true
556   Записывает в DisplayBorderImage значение true
```

<a id="sym-151694"></a>

## SNamingTokensEditableTextBox::ExitEditingMode

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 560 · function

```
void SNamingTokensEditableTextBox::ExitEditingMode()
```

AST · строки 560–569

```
562 Если (bSupportInlineEdit)
565   Вызывает SetVisibility(EVisibility::HitTestInvisible)
566   Записывает в DisplayTokenIcon значение false
567   Записывает в DisplayBorderImage значение false
```

<a id="sym-151695"></a>

## SNamingTokensEditableTextBox::ValidateTokenizedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 571 · function

```
bool SNamingTokensEditableTextBox::ValidateTokenizedText(const FText & InTokenizedText)
```

AST · строки 571–596

```
573 Объявляет — FText ErrorMessage;
575 Если (!ValidateTokenArgs(InTokenizedText, ErrorMessage))
577   Вызывает SetError(ErrorMessage)
578   Возвращает false
581 Если (OnValidateTokenizedText.IsBound() && !OnValidateTokenizedText.Execute(InTokenizedText, ErrorMessage))
583   Вызывает SetError(ErrorMessage)
584   Возвращает false
588 Если (!ValidateTokenBraces(InTokenizedText, ErrorMessage))
590   Вызывает SetError(ErrorMessage)
591   Возвращает true
594 Вызывает SetError(FText::GetEmpty())
595 Возвращает true
```

<a id="sym-151696"></a>

## SNamingTokensEditableTextBox::ValidateTokenBraces

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 598 · function

```
bool SNamingTokensEditableTextBox::ValidateTokenBraces(const FText & InTokenizedText,FText & OutError)
```

AST · строки 598–640

```
601 Объявляет — int32 OpenBraceCount = 0;
602 Объявляет — int32 CloseBraceCount = 0;
604 Объявляет — bool bLastBraceWasOpen = false;
606 Объявляет — auto GetUnbalancedBracesMessage = []() { return LOCTEXT("TemplateTextUnbalancedBracingError", "An unbalanced brace was detected. Please ensure that all braces are properly closed."); };
611 Объявляет — FString TextString = InTokenizedText.ToString();
612 Перебор — for (const TCHAR& Char : TextString)
614   Если (Char == TEXT('{'))
616     Операция — ++OpenBraceCount
619     Если (bLastBraceWasOpen)
621       Записывает в OutError значение GetUnbalancedBracesMessage()
622       Выходит из ближайшего цикла или switch — break;
625     Записывает в bLastBraceWasOpen значение true
627   Иначе
627     Если (Char == TEXT('}'))
629       Операция — ++CloseBraceCount
630       Записывает в bLastBraceWasOpen значение false
634 Если (OpenBraceCount != CloseBraceCount)
636   Записывает в OutError значение GetUnbalancedBracesMessage()
639 Возвращает OutError.IsEmpty()
```

<a id="sym-151697"></a>

## SNamingTokensEditableTextBox::ValidateTokenBraces::__anon49f0dce70602

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 607 · function

```
SNamingTokensEditableTextBox::ValidateTokenBraces::__anon49f0dce70602()
```

Лямбда AST · строки 607–609

```
606 Захват лямбды — []
608 Возвращает LOCTEXT("TemplateTextUnbalancedBracingError", "An unbalanced brace was detected. Please ensure that all braces are properly closed.")
```

<a id="sym-151698"></a>

## SNamingTokensEditableTextBox::ValidateTokenArgs

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 642 · function

```
bool SNamingTokensEditableTextBox::ValidateTokenArgs(const FText & InTokenizedText,FText & OutError)
```

AST · строки 642–672

```
644 Объявляет — TConstArrayView<FString> ValidArgs = ValidArguments.Get();
645 Если (ValidArgs.IsEmpty())
648   Возвращает true
651 Объявляет — TArray<FString> FoundArgs;
652 Если (!ParseArgs(InTokenizedText.ToString(), FoundArgs))
655   Возвращает true
659 Перебор — for (const FString& FoundArg : FoundArgs)
661   Если (!ValidArgs.ContainsByPredicate([FoundArg](const FString& InValidArg) { return InValidArg.Equals(FoundArg, ESearchCase::IgnoreCase); }))
666     Записывает в OutError значение LOCTEXT("TemplateTextInvalidArgError", "An argument/token was found that doesn't match any of the provided valid argument names.")
667     Возвращает false
671 Возвращает true
```

<a id="sym-151699"></a>

## SNamingTokensEditableTextBox::ValidateTokenArgs::__anon49f0dce70702

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 662 · function

```
SNamingTokensEditableTextBox::ValidateTokenArgs::__anon49f0dce70702(const FString& InValidArg)
```

Лямбда AST · строки 662–664

```
661 Захват лямбды — [FoundArg]
663 Возвращает InValidArg.Equals(FoundArg, ESearchCase::IgnoreCase)
```

<a id="sym-151700"></a>

## SNamingTokensEditableTextBox::ParseArgs

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 674 · function

```
bool SNamingTokensEditableTextBox::ParseArgs(const FString & InTokenizedTextString,TArray<FString> & OutArgs)
```

AST · строки 674–678

```
676 Записывает в OutArgs значение UE::NamingTokens::Utils::GetTokenKeysFromString(InTokenizedTextString)
677 Возвращает !OutArgs.IsEmpty()
```

<a id="sym-151701"></a>

## SNamingTokensEditableTextBox::OnEditableTextChanged

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 680 · function

```
void SNamingTokensEditableTextBox::OnEditableTextChanged(const FText & InTokenizedText)
```

AST · строки 680–687

```
682 Вызывает OnTokenizedTextChanged.ExecuteIfBound(InTokenizedText)
684 Вызывает ValidateTokenizedText(InTokenizedText)
686 Вызывает UpdateFilters()
```

<a id="sym-151702"></a>

## SNamingTokensEditableTextBox::OnEditableTextCommitted

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 689 · function

```
void SNamingTokensEditableTextBox::OnEditableTextCommitted(const FText & InTokenizedText,ETextCommit::Type InCommitType)
```

AST · строки 689–730

```
698 Если (CanDisplayResolvedText.Get(true) && ResolvedText.IsSet() && !TokenizedText.Get().EqualTo(ResolvedText.Get()) && InTokenizedText.EqualTo(ResolvedText.Get()))
700   Завершает вызов без значения
703 Если (DropdownAnchor.IsValid())
705   Объявляет — const EFocusCause DropdownFocusType = DropdownAnchor->HasAnyUserFocus().Get(EFocusCause::Cleared);
707   Если (InCommitType != ETextCommit::OnUserMovedFocus && DropdownFocusType == EFocusCause::Cleared)
709     Вызывает CloseSuggestionDropdown()
713 Вызывает ExitEditingMode()
715 Если (!ValidateTokenizedText(InTokenizedText))
718   Вызывает SetError(FText::GetEmpty())
719   Завершает вызов без значения
722 Если (!TokenizedText.IsBound())
724   Вызывает TokenizedText.Set(InTokenizedText)
727 Вызывает OnTokenizedTextCommitted.ExecuteIfBound(InTokenizedText, InCommitType)
729 Вызывает EvaluateNamingTokens()
```

<a id="sym-151703"></a>

## SNamingTokensEditableTextBox::UpdateFilters

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 732 · function

```
void SNamingTokensEditableTextBox::UpdateFilters() const
```

AST · строки 732–743

```
734 Если (EditableText.IsValid() && FilterWidget.IsValid() && DropdownAnchor.IsValid() && DropdownAnchor->IsOpen())
738   Если (const TSharedPtr<FCursorTokenData> TokenLocation = GetCurrentCursorTokenData())
740     Вызывает FilterWidget->FilterTreeItems(TokenLocation->EnteredWord)
```

<a id="sym-151704"></a>

## SNamingTokensEditableTextBox::OpenOrCloseSuggestionDropdown

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 745 · function

```
void SNamingTokensEditableTextBox::OpenOrCloseSuggestionDropdown() const
```

AST · строки 745–764

```
747 Если (DropdownAnchor.IsValid())
749   Если (const TSharedPtr<FCursorTokenData> TokenLocation = GetCurrentCursorTokenData())
751     Объявляет — const bool bLastTokenDataChanged = !LastCursorTokenData.IsValid() || LastCursorTokenData->EnteredWord != TokenLocation->EnteredWord;
752     Записывает в LastCursorTokenData значение TokenLocation
753     Вызывает OpenSuggestionDropdown()
754     Если (bLastTokenDataChanged)
756       Вызывает UpdateFilters()
759   Иначе
761     Вызывает CloseSuggestionDropdown()
```

<a id="sym-151705"></a>

## SNamingTokensEditableTextBox::OpenOrCloseSuggestionDropdownNextTick

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 766 · function

```
void SNamingTokensEditableTextBox::OpenOrCloseSuggestionDropdownNextTick() const
```

AST · строки 766–780

```
768 Если (!bModifyingSuggestionDropdown && DropdownAnchor.IsValid())
770   Записывает в bModifyingSuggestionDropdown значение true
772   Вызывает const_cast<SNamingTokensEditableTextBox*>(this)->RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) { bModifyingSuggestionDropdown = false; OpenOrCloseSuggestionDropdown(); return EActiveTimerReturnType::Stop; }))
```

<a id="sym-151706"></a>

## SNamingTokensEditableTextBox::OpenOrCloseSuggestionDropdownNextTick::__anon49f0dce70802

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 774 · function

```
SNamingTokensEditableTextBox::OpenOrCloseSuggestionDropdownNextTick::__anon49f0dce70802(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 774–778

```
773 Захват лямбды — [this]
775 Записывает в bModifyingSuggestionDropdown значение false
776 Вызывает OpenOrCloseSuggestionDropdown()
777 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-151707"></a>

## SNamingTokensEditableTextBox::OpenSuggestionDropdown

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 782 · function

```
void SNamingTokensEditableTextBox::OpenSuggestionDropdown() const
```

AST · строки 782–789

```
784 Вызывает check(DropdownAnchor.IsValid())
785 Если (!DropdownAnchor->IsOpen())
787   Вызывает DropdownAnchor->SetIsOpen(true, false)
```

<a id="sym-151708"></a>

## SNamingTokensEditableTextBox::CloseSuggestionDropdown

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 791 · function

```
void SNamingTokensEditableTextBox::CloseSuggestionDropdown() const
```

AST · строки 791–798

```
793 Если (DropdownAnchor.IsValid() && DropdownAnchor->IsOpen())
795   Вызывает DropdownAnchor->SetIsOpen(false, false)
797 Вызывает LastCursorTokenData.Reset()
```

<a id="sym-151709"></a>

## SNamingTokensEditableTextBox::GetCurrentCursorTokenData

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 800 · function

```
TSharedPtr<SNamingTokensEditableTextBox::FCursorTokenData> SNamingTokensEditableTextBox::GetCurrentCursorTokenData() const
```

AST · строки 800–868

```
802 Вызывает check(EditableText.IsValid())
804 Объявляет — const FTextLocation Cursor = EditableText->GetCursorLocation();
806 Объявляет — FString Line;
807 Вызывает EditableText->GetTextLine(Cursor.GetLineIndex(), Line)
809 Объявляет — const int32 CursorOffset = Cursor.GetOffset();
810 Если (CursorOffset < 0 || CursorOffset >= Line.Len())
812   Возвращает nullptr
816 Объявляет — const FString Left = Line.Left(CursorOffset);
818 Объявляет — int32 LastOpen = INDEX_NONE;
819 Объявляет — int32 LastClose = INDEX_NONE;
820 Вызывает Left.FindLastChar(TEXT('{'), LastOpen)
821 Вызывает Left.FindLastChar(TEXT('}'), LastClose)
824 Если (LastOpen == INDEX_NONE || (LastClose != INDEX_NONE && LastClose > LastOpen))
826   Возвращает nullptr
830 Объявляет — const FString Right = Line.Mid(CursorOffset);
832 Объявляет — const int32 NextClose = Right.Find(TEXT("}"), ESearchCase::CaseSensitive);
833 Объявляет — const int32 NextOpen = Right.Find(TEXT("{"), ESearchCase::CaseSensitive);
836 Если (NextClose == INDEX_NONE || (NextOpen != INDEX_NONE && NextOpen < NextClose))
838   Возвращает nullptr
841 Объявляет — const int32 NextCloseOffset = CursorOffset + NextClose;
843 Объявляет — TSharedRef<FCursorTokenData> CursorTokenData = MakeShared<FCursorTokenData>();
844 Записывает в CursorTokenData->StartLocation значение FTextLocation(Cursor.GetLineIndex(), LastOpen + 1 /* Offset for token */)
845 Записывает в CursorTokenData->EndLocation значение FTextLocation(Cursor.GetLineIndex(), NextCloseOffset)
846 Записывает в CursorTokenData->Length значение NextCloseOffset - LastOpen
850 Объявляет — FString Between = Line.Mid(LastOpen + 1, NextCloseOffset - (LastOpen + 1));
851 Вызывает Between.TrimStartAndEndInline()
854 Объявляет — const FRegexPattern Pattern(TEXT("([A-Za-z0-9_ ]+(?::[A-Za-z0-9_ ]+)*:?)"));
855 Объявляет — FRegexMatcher Matcher(Pattern, Between);
857 Объявляет — FString CurrentWord;
858 Цикл с условием — while (Matcher.FindNext())
860   Записывает в CurrentWord значение Matcher.GetCaptureGroup(1).TrimStartAndEnd()
861   Выходит из ближайшего цикла или switch — break;
864 Записывает в CursorTokenData->EnteredWord значение MoveTemp(CurrentWord)
867 Возвращает CursorTokenData
```

<a id="sym-151710"></a>

## SNamingTokensEditableTextBox::OnGetDropdownContent

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 870 · function

```
TSharedRef<SWidget> SNamingTokensEditableTextBox::OnGetDropdownContent()
```

AST · строки 870–882

```
872 Если (!bEnableSuggestionDropdown)
874   Возвращает SNullWidget::NullWidget
876 Объявляет — TSharedRef<SNamingTokenDataTreeViewWidget> Widget = SAssignNew(FilterWidget, SNamingTokenDataTreeViewWidget) .OnItemSelected(this, &SNamingTokensEditableTextBox::OnSuggestionCommitted) .OnFocused(this, &SNamingTokensEditableTextBox::OnSuggestionDropdownReceivedFocus) .FilterArgs(NamingTokenFilterArgs) .NamespacePriority(NamespaceSuggestionPriority);
881 Возвращает Widget
```

<a id="sym-151711"></a>

## SNamingTokensEditableTextBox::OnEditableTextKeyChar

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 884 · function

```
FReply SNamingTokensEditableTextBox::OnEditableTextKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent) const
```

AST · строки 884–916

```
886 Если (InCharacterEvent.GetCharacter() == TEXT('{'))
889   Вызывает EditableText->DeleteSelectedText()
890   Объявляет — const FTextLocation FilterCursorLocation = EditableText->GetCursorLocation();
891   Вызывает EditableText->InsertTextAtCursor(TEXT("}"))
892   Вызывает EditableText->GoTo(FilterCursorLocation)
894 Иначе
894   Если (InCharacterEvent.GetCharacter() == TEXT('}'))
898     Объявляет — const FTextLocation CursorLocation = EditableText->GetCursorLocation();
900     Объявляет — FString Line;
901     Вызывает EditableText->GetTextLine(CursorLocation.GetLineIndex(), Line)
903     Если (CursorLocation.GetOffset() < Line.Len())
905       Объявляет — const TCHAR NextCharacter = EditableText->GetCharacterAt(CursorLocation);
906       Если (NextCharacter == TEXT('}'))
908         Объявляет — const FTextLocation NextCursorLocation(CursorLocation.GetLineIndex(), CursorLocation.GetOffset() + 1);
909         Вызывает EditableText->GoTo(NextCursorLocation)
910         Возвращает FReply::Handled()
915 Возвращает FReply::Unhandled()
```

<a id="sym-151712"></a>

## SNamingTokensEditableTextBox::OnEditableTextKeyDown

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 918 · function

```
FReply SNamingTokensEditableTextBox::OnEditableTextKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent) const
```

AST · строки 918–944

```
920 Объявляет — const FKey Key = InKeyEvent.GetKey();
923 Если (Key == EKeys::Enter && DropdownAnchor.IsValid() && DropdownAnchor->IsOpen() && FilterWidget.IsValid())
925   Вызывает OnSuggestionSelected(FilterWidget->GetSelectedItem())
926   Возвращает FReply::Handled()
929 Если (!(Key == EKeys::Escape || Key == EKeys::Tab || Key == EKeys::Enter))
933   Вызывает OpenOrCloseSuggestionDropdownNextTick()
936 Если (DropdownAnchor.IsValid() && DropdownAnchor->IsOpen() && FilterWidget.IsValid() && FilterWidget->ForwardKeyEventForNavigation(InKeyEvent))
940   Возвращает FReply::Handled().SetUserFocus(EditableText.ToSharedRef(), EFocusCause::OtherWidgetLostFocus)
943 Возвращает FReply::Unhandled()
```

<a id="sym-151713"></a>

## SNamingTokensEditableTextBox::OnEditableTextCursorMoved

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 946 · function

```
void SNamingTokensEditableTextBox::OnEditableTextCursorMoved(const FTextLocation & NewCursorPosition)
```

AST · строки 946–961

```
948 Объявляет — const FTextSelection CurrentSelection = EditableText->GetSelection();
949 Объявляет — const FTextLocation& Begin = CurrentSelection.GetBeginning();
950 Объявляет — const FTextLocation& End = CurrentSelection.GetEnd();
953 Объявляет — const bool bIsSelected = (Begin.IsValid() && End.IsValid() && Begin < End) && (((Begin < NewCursorPosition) && (NewCursorPosition < End)) || (NewCursorPosition == Begin || NewCursorPosition == End));
957 Если (!bIsSelected || (DropdownAnchor.IsValid() && DropdownAnchor->IsOpen()))
959   Вызывает OpenOrCloseSuggestionDropdown()
```

<a id="sym-151714"></a>

## SNamingTokensEditableTextBox::OnSuggestionSelected

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 963 · function

```
void SNamingTokensEditableTextBox::OnSuggestionSelected(TSharedPtr<FNamingTokenDataTreeItem> SelectedItem) const
```

AST · строки 963–1007

```
965 Если (SelectedItem.IsValid())
967   Если (const TSharedPtr<FCursorTokenData> TokenLocation = GetCurrentCursorTokenData())
970     Объявляет — bool bIsFullyQualified = !SelectedItem->bIsGlobal || bFullyQualifyGlobalTokenSuggestions;
971     Если (!bFullyQualifyFilteredNamespaces && NamingTokenFilterArgs.AdditionalNamespacesToInclude.Contains(SelectedItem->Namespace))
973       Записывает в bIsFullyQualified значение false
976     Объявляет — FString TextToInsert = SelectedItem->ToString(bIsFullyQualified);
977     Если (SelectedItem->IsNamespace())
980       Обновляет TextToInsert операцией += с UE::NamingTokens::Utils::GetNamespaceDelimiter()
982     Иначе
985       Вызывает CloseSuggestionDropdown()
989     Вызывает EditableText->GoTo(TokenLocation->StartLocation)
990     Вызывает EditableText->SelectText(TokenLocation->StartLocation, TokenLocation->EndLocation)
993     Вызывает EditableText->InsertTextAtCursor(FText::FromString(TextToInsert))
995     Если (SelectedItem->IsNamespace())
997       Вызывает UpdateFilters()
999     Иначе
999       Если (const TSharedPtr<FCursorTokenData> FinalizedTokenLocation = GetCurrentCursorTokenData())
1002         Объявляет — const FTextLocation AfterBracket(FinalizedTokenLocation->EndLocation.GetLineIndex(), FinalizedTokenLocation->EndLocation.GetOffset() + 1);
1003         Вызывает EditableText->GoTo(AfterBracket)
```

<a id="sym-151715"></a>

## SNamingTokensEditableTextBox::OnSuggestionCommitted

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 1009 · function

```
void SNamingTokensEditableTextBox::OnSuggestionCommitted(TSharedPtr<FNamingTokenDataTreeItem> SelectedItem)
```

AST · строки 1009–1022

```
1012 Вызывает OnSuggestionSelected(SelectedItem)
1014 Объявляет — const FText EnteredText = EditableText->GetPlainText();
1017 Вызывает OnEditableTextCommitted(EnteredText, ETextCommit::Type::OnUserMovedFocus)
1020 Вызывает FSlateApplication::Get().SetKeyboardFocus(EditableText, EFocusCause::OtherWidgetLostFocus)
1021 Вызывает FSlateApplication::Get().SetUserFocus(0, EditableText, EFocusCause::OtherWidgetLostFocus)
```

<a id="sym-151716"></a>

## SNamingTokensEditableTextBox::OnSuggestionDropdownReceivedFocus

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Private/SNamingTokensEditableTextBox.cpp, строка 1024 · function

```
void SNamingTokensEditableTextBox::OnSuggestionDropdownReceivedFocus() const
```

AST · строки 1024–1030

```
1029 Вызывает FSlateApplication::Get().SetKeyboardFocus(EditableText, EFocusCause::WindowActivate)
```

<a id="sym-151717"></a>

## UNamingTokensEditableText::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 22 · prototype

```
UNamingTokensEditableText::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnPreEvaluateNamingTokens)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreEvaluateNamingTokens). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-151718"></a>

## UNamingTokensEditableText::UNamingTokensEditableText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 24 · prototype

```
UNamingTokensEditableText::UNamingTokensEditableText()
```

[Разбор связанной реализации](symbols-0152.md#sym-151556)

<a id="sym-151719"></a>

## UNamingTokensEditableText::GetResolvedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 28 · prototype

```
const FText & UNamingTokensEditableText::GetResolvedText() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151557)

Комментарий исходника

```
Retrieve the evaluated text.
```

<a id="sym-151720"></a>

## UNamingTokensEditableText::GetTokenizedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 32 · prototype

```
const FText & UNamingTokensEditableText::GetTokenizedText() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151558)

Комментарий исходника

```
Retrieve the raw token text.
```

<a id="sym-151721"></a>

## UNamingTokensEditableText::SetWidgetArgumentStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 36 · prototype

```
void UNamingTokensEditableText::SetWidgetArgumentStyle(const FTextBlockStyle & InWidgetStyle)
```

[Разбор связанной реализации](symbols-0152.md#sym-151559)

Комментарий исходника

```
Sets the argument style to use for the widget.
```

<a id="sym-151722"></a>

## UNamingTokensEditableText::SetBackgroundColor

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 40 · prototype

```
void UNamingTokensEditableText::SetBackgroundColor(const FSlateColor & InColor)
```

[Разбор связанной реализации](symbols-0152.md#sym-151560)

Комментарий исходника

```
Set the background color.
```

<a id="sym-151723"></a>

## UNamingTokensEditableText::SetContexts

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 44 · prototype

```
void UNamingTokensEditableText::SetContexts(const TArray<UObject * > & InContexts)
```

[Разбор связанной реализации](symbols-0152.md#sym-151561)

Комментарий исходника

```
Set the contexts to use during evaluation.
```

<a id="sym-151724"></a>

## UNamingTokensEditableText::SetDisplayTokenIcon

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 48 · prototype

```
void UNamingTokensEditableText::SetDisplayTokenIcon(bool bValue)
```

[Разбор связанной реализации](symbols-0152.md#sym-151562)

Комментарий исходника

```
Set whether the token icon is displayed.
```

<a id="sym-151725"></a>

## UNamingTokensEditableText::SetDisplayErrorMessage

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 52 · prototype

```
void UNamingTokensEditableText::SetDisplayErrorMessage(bool bValue)
```

[Разбор связанной реализации](symbols-0152.md#sym-151563)

Комментарий исходника

```
Set whether error messages are displayed for token formatting.
```

<a id="sym-151726"></a>

## UNamingTokensEditableText::SetDisplayBorderImage

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 56 · prototype

```
void UNamingTokensEditableText::SetDisplayBorderImage(bool bValue)
```

[Разбор связанной реализации](symbols-0152.md#sym-151564)

Комментарий исходника

```
Set the background color of the border image.
```

<a id="sym-151727"></a>

## UNamingTokensEditableText::GetDisplayTokenIcon

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 60 · prototype

```
bool UNamingTokensEditableText::GetDisplayTokenIcon() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151565)

Комментарий исходника

```
If the token icon should be displayed.
```

<a id="sym-151728"></a>

## UNamingTokensEditableText::GetDisplayErrorMessage

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 64 · prototype

```
bool UNamingTokensEditableText::GetDisplayErrorMessage() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151566)

Комментарий исходника

```
If the error icon should be displayed.
```

<a id="sym-151729"></a>

## UNamingTokensEditableText::GetDisplayBorderImage

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 68 · prototype

```
bool UNamingTokensEditableText::GetDisplayBorderImage() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151567)

Комментарий исходника

```
If the border image should be displayed.
```

<a id="sym-151730"></a>

## UNamingTokensEditableText::SetCanDisplayResolvedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 72 · prototype

```
void UNamingTokensEditableText::SetCanDisplayResolvedText(bool bValue)
```

[Разбор связанной реализации](symbols-0152.md#sym-151568)

Комментарий исходника

```
Set whether we can display resolved text or not.
```

<a id="sym-151731"></a>

## UNamingTokensEditableText::GetCanDisplayResolvedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 76 · prototype

```
bool UNamingTokensEditableText::GetCanDisplayResolvedText() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151569)

Комментарий исходника

```
Get if we can display resolved text.
```

<a id="sym-151732"></a>

## UNamingTokensEditableText::SetShowUnknownTokenWarning

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 80 · prototype

```
void UNamingTokensEditableText::SetShowUnknownTokenWarning(bool bValue)
```

[Разбор связанной реализации](symbols-0152.md#sym-151570)

Комментарий исходника

```
Set whether the widget should warn when token(s) in the tokenized text are not recognized.
```

<a id="sym-151733"></a>

## UNamingTokensEditableText::GetShowUnknownTokenWarning

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 84 · prototype

```
bool UNamingTokensEditableText::GetShowUnknownTokenWarning() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151571)

Комментарий исходника

```
Get whether the widget warns when token(s) in the tokenized text are not recognized.
```

<a id="sym-151734"></a>

## UNamingTokensEditableText::SetShowUnsetTokenWarning

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 88 · prototype

```
void UNamingTokensEditableText::SetShowUnsetTokenWarning(bool bValue)
```

[Разбор связанной реализации](symbols-0152.md#sym-151572)

Комментарий исходника

```
Set whether the widget should warn when token(s) in the tokenized text evaluate to an empty value.
```

<a id="sym-151735"></a>

## UNamingTokensEditableText::GetShowUnsetTokenWarning

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 92 · prototype

```
bool UNamingTokensEditableText::GetShowUnsetTokenWarning() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151573)

Комментарий исходника

```
Get whether the widget warns when token(s) in the tokenized text evaluate to an empty value.
```

<a id="sym-151736"></a>

## UNamingTokensEditableText::PostEditChangeProperty

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 95 · prototype

```
void UNamingTokensEditableText::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0152.md#sym-151574)

<a id="sym-151737"></a>

## UNamingTokensEditableText::RebuildWidget

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 100 · prototype

```
TSharedRef<SWidget> UNamingTokensEditableText::RebuildWidget()
```

[Разбор связанной реализации](symbols-0152.md#sym-151575)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-151738"></a>

## UNamingTokensEditableText::SynchronizeProperties

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 101 · prototype

```
void UNamingTokensEditableText::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0152.md#sym-151576)

<a id="sym-151739"></a>

## UNamingTokensEditableText::ReleaseSlateResources

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 105 · prototype

```
void UNamingTokensEditableText::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0152.md#sym-151577)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-151740"></a>

## UNamingTokensEditableText::CanDisplayResolvedTextAttribute

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 110 · prototype

```
bool UNamingTokensEditableText::CanDisplayResolvedTextAttribute() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151578)

Комментарий исходника

```
Calculate if we're allowed to display the resolved text.
```

<a id="sym-151741"></a>

## UNamingTokensEditableText::OnPreEvaluateNamingTokensCallback

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/NamingTokensEditableText.h, строка 113 · prototype

```
void UNamingTokensEditableText::OnPreEvaluateNamingTokensCallback()
```

[Разбор связанной реализации](symbols-0152.md#sym-151579)

Комментарий исходника

```
Callback when we are evaluating tokens.
```

<a id="sym-151742"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 22 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTokenizedTextEvaluated,const FText &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTokenizedTextEvaluated,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-151743"></a>

## SNamingTokensEditableTextBox::SLATE_BEGIN_ARGS

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 30 · function

```
SNamingTokensEditableTextBox::SLATE_BEGIN_ARGS(SNamingTokensEditableTextBox)
```

AST · строки 30–48

```
31 Инициализирует — : _Style(nullptr) , _ArgumentStyle(nullptr) , _ShouldEvaluateTokens(true) , _EvaluationFrequency(0.0f) , _AllowMultiLine(false) , _IsReadOnly(false) , _CanDisplayResolvedText(true) , _DisplayTokenIcon(true) , _DisplayErrorMessage(true) , _DisplayBorderImage(true) , _TextBoxPadding() , _SupportInlineEdit(false) , _EnableSuggestionDropdown(true) , _FullyQualifyGlobalTokenSuggestions(false) , _FullyQualifyFilteredNamespaces(false) , _ShowUnknownTokenWarning(true) , _ShowUnsetTokenWarning(false)
48 Пустое тело функции.
```

<a id="sym-151744"></a>

## SNamingTokensEditableTextBox::SLATE_STYLE_ARGUMENT

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 50 · prototype

```
SNamingTokensEditableTextBox::SLATE_STYLE_ARGUMENT(FEditableTextBoxStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The styling of the textbox.
```

<a id="sym-151745"></a>

## SNamingTokensEditableTextBox::GetEditableText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 148 · function

```
TSharedPtr<SMultiLineEditableText> SNamingTokensEditableTextBox::GetEditableText() const
```

AST · строки 148–148

```
148 Возвращает EditableText
```

<a id="sym-151746"></a>

## SNamingTokensEditableTextBox::SetTokenizedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 151 · prototype

```
void SNamingTokensEditableTextBox::SetTokenizedText(const FText & InText)
```

[Разбор связанной реализации](symbols-0152.md#sym-151667)

Комментарий исходника

```
Set the current tokenized text.
```

<a id="sym-151747"></a>

## SNamingTokensEditableTextBox::GetBoundText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 154 · function

```
const TAttribute<FText> & SNamingTokensEditableTextBox::GetBoundText() const
```

Границы Ctags · строки 154–154

```
154 Возвращает BoundText
```

<a id="sym-151748"></a>

## SNamingTokensEditableTextBox::GetResolvedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 157 · prototype

```
const FText & SNamingTokensEditableTextBox::GetResolvedText() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151668)

Комментарий исходника

```
Retrieve the resolved text.
```

<a id="sym-151749"></a>

## SNamingTokensEditableTextBox::GetTokenizedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 160 · prototype

```
const FText & SNamingTokensEditableTextBox::GetTokenizedText() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151669)

Комментарий исходника

```
Retrieve the raw tokenized text.
```

<a id="sym-151750"></a>

## SNamingTokensEditableTextBox::SetNormalStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 163 · prototype

```
void SNamingTokensEditableTextBox::SetNormalStyle(const FEditableTextBoxStyle * InNormalStyle)
```

[Разбор связанной реализации](symbols-0152.md#sym-151670)

Комментарий исходника

```
Sets the style to use.
```

<a id="sym-151751"></a>

## SNamingTokensEditableTextBox::SetArgumentStyle

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 166 · prototype

```
void SNamingTokensEditableTextBox::SetArgumentStyle(const FTextBlockStyle * InArgumentStyle)
```

[Разбор связанной реализации](symbols-0152.md#sym-151671)

Комментарий исходника

```
Sets the argument style to use.
```

<a id="sym-151752"></a>

## SNamingTokensEditableTextBox::SetSupportInlineEdit

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 169 · prototype

```
void SNamingTokensEditableTextBox::SetSupportInlineEdit(bool bInSupportInlineEdit)
```

[Разбор связанной реализации](symbols-0152.md#sym-151672)

Комментарий исходника

```
If the textbox should look and behave like an inline editable textbox
```

<a id="sym-151753"></a>

## SNamingTokensEditableTextBox::SetEnableSuggestionDropdown

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 172 · prototype

```
void SNamingTokensEditableTextBox::SetEnableSuggestionDropdown(bool bInEnableSuggestionDropdown)
```

[Разбор связанной реализации](symbols-0152.md#sym-151673)

Комментарий исходника

```
If the suggestion box should be enabled.
```

<a id="sym-151754"></a>

## SNamingTokensEditableTextBox::SetFilterArgs

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 175 · prototype

```
void SNamingTokensEditableTextBox::SetFilterArgs(const FNamingTokenFilterArgs & InFilterArgs)
```

[Разбор связанной реализации](symbols-0152.md#sym-151674)

Комментарий исходника

```
Provide filter args to use during evaluation.
```

<a id="sym-151755"></a>

## SNamingTokensEditableTextBox::SetFullyQualifyFilteredNamespaces

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 178 · prototype

```
void SNamingTokensEditableTextBox::SetFullyQualifyFilteredNamespaces(bool bNewValue)
```

[Разбор связанной реализации](symbols-0152.md#sym-151675)

Комментарий исходника

```
Set whether namespaces under FilterArgs.AdditionalNamespacesToInclude should autocomplete.
```

<a id="sym-151756"></a>

## SNamingTokensEditableTextBox::SetNamespaceSuggestionPriority

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 181 · prototype

```
void SNamingTokensEditableTextBox::SetNamespaceSuggestionPriority(const TArray<FString> & InNamespaces)
```

[Разбор связанной реализации](symbols-0152.md#sym-151676)

Комментарий исходника

```
Set the namespace priority to use when sorting dropdown suggestions.
```

<a id="sym-151757"></a>

## SNamingTokensEditableTextBox::SetContexts

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 184 · prototype

```
void SNamingTokensEditableTextBox::SetContexts(const TArray<UObject * > & InContexts)
```

[Разбор связанной реализации](symbols-0152.md#sym-151677)

Комментарий исходника

```
Provide contexts to naming token evaluation.
```

<a id="sym-151758"></a>

## SNamingTokensEditableTextBox::SetShowUnknownTokenWarning

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 187 · prototype

```
void SNamingTokensEditableTextBox::SetShowUnknownTokenWarning(bool bNewValue)
```

[Разбор связанной реализации](symbols-0152.md#sym-151678)

Комментарий исходника

```
Set whether the widget should warn when token(s) in the tokenized text are not recognized.
```

<a id="sym-151759"></a>

## SNamingTokensEditableTextBox::SetShowUnsetTokenWarning

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 190 · prototype

```
void SNamingTokensEditableTextBox::SetShowUnsetTokenWarning(bool bNewValue)
```

[Разбор связанной реализации](symbols-0152.md#sym-151679)

Комментарий исходника

```
Set whether the widget should warn when token(s) in the tokenized text evaluate to an empty value.
```

<a id="sym-151760"></a>

## SNamingTokensEditableTextBox::EvaluateNamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 193 · prototype

```
void SNamingTokensEditableTextBox::EvaluateNamingTokens()
```

[Разбор связанной реализации](symbols-0152.md#sym-151680)

Комментарий исходника

```
Evaluate the token text and update the resolved text.
```

<a id="sym-151761"></a>

## SNamingTokensEditableTextBox::EnterEditingMode

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 196 · prototype

```
void SNamingTokensEditableTextBox::EnterEditingMode()
```

[Разбор связанной реализации](symbols-0152.md#sym-151693)

Комментарий исходника

```
If inline editing is supported, gives focus to the editable text, and sets the visibility and display options to resemble an editable textbox
```

<a id="sym-151762"></a>

## SNamingTokensEditableTextBox::ExitEditingMode

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 199 · prototype

```
void SNamingTokensEditableTextBox::ExitEditingMode()
```

[Разбор связанной реализации](symbols-0152.md#sym-151694)

Комментарий исходника

```
If inline editing is supported, sets the visibility and display options to resemble a read-only textblock
```

<a id="sym-151763"></a>

## SNamingTokensEditableTextBox::GetText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 203 · prototype

```
FText SNamingTokensEditableTextBox::GetText() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151683)

Комментарий исходника

```
@return Text contents based on current state
```

<a id="sym-151764"></a>

## SNamingTokensEditableTextBox::GetBorderImage

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 205 · prototype

```
const FSlateBrush * SNamingTokensEditableTextBox::GetBorderImage() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151684)

<a id="sym-151765"></a>

## SNamingTokensEditableTextBox::GetBorderBackgroundColor

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 207 · prototype

```
FSlateColor SNamingTokensEditableTextBox::GetBorderBackgroundColor() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151685)

Комментарий исходника

```
The background color for the border.
```

<a id="sym-151766"></a>

## SNamingTokensEditableTextBox::GetForegroundColor

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 208 · prototype

```
FSlateColor SNamingTokensEditableTextBox::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151686)

<a id="sym-151767"></a>

## SNamingTokensEditableTextBox::SetError

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 210 · prototype

```
void SNamingTokensEditableTextBox::SetError(const FText & InError) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151687)

<a id="sym-151768"></a>

## SNamingTokensEditableTextBox::SupportsKeyboardFocus

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 212 · prototype

```
bool SNamingTokensEditableTextBox::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151688)

<a id="sym-151769"></a>

## SNamingTokensEditableTextBox::HasKeyboardFocus

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 213 · prototype

```
bool SNamingTokensEditableTextBox::HasKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151689)

<a id="sym-151770"></a>

## SNamingTokensEditableTextBox::OnFocusReceived

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 214 · prototype

```
FReply SNamingTokensEditableTextBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0152.md#sym-151690)

<a id="sym-151771"></a>

## SNamingTokensEditableTextBox::OnFocusChanging

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 215 · prototype

```
void SNamingTokensEditableTextBox::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0152.md#sym-151691)

<a id="sym-151772"></a>

## SNamingTokensEditableTextBox::OnKeyDown

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 216 · prototype

```
FReply SNamingTokensEditableTextBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0152.md#sym-151692)

<a id="sym-151773"></a>

## SNamingTokensEditableTextBox::ValidateTokenizedText

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 218 · prototype

```
bool SNamingTokensEditableTextBox::ValidateTokenizedText(const FText & InTokenizedText)
```

[Разбор связанной реализации](symbols-0152.md#sym-151695)

<a id="sym-151774"></a>

## SNamingTokensEditableTextBox::ValidateTokenBraces

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 219 · prototype

```
bool SNamingTokensEditableTextBox::ValidateTokenBraces(const FText & InTokenizedText,FText & OutError)
```

[Разбор связанной реализации](symbols-0152.md#sym-151696)

<a id="sym-151775"></a>

## SNamingTokensEditableTextBox::ValidateTokenArgs

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 220 · prototype

```
bool SNamingTokensEditableTextBox::ValidateTokenArgs(const FText & InTokenizedText,FText & OutError)
```

[Разбор связанной реализации](symbols-0152.md#sym-151698)

<a id="sym-151776"></a>

## SNamingTokensEditableTextBox::ParseArgs

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 222 · prototype

```
bool SNamingTokensEditableTextBox::ParseArgs(const FString & InTokenizedTextString,TArray<FString> & OutArgs)
```

[Разбор связанной реализации](symbols-0152.md#sym-151700)

<a id="sym-151777"></a>

## SNamingTokensEditableTextBox::OnEditableTextChanged

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 224 · prototype

```
void SNamingTokensEditableTextBox::OnEditableTextChanged(const FText & InTokenizedText)
```

[Разбор связанной реализации](symbols-0152.md#sym-151701)

<a id="sym-151778"></a>

## SNamingTokensEditableTextBox::OnEditableTextCommitted

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 225 · prototype

```
void SNamingTokensEditableTextBox::OnEditableTextCommitted(const FText & InTokenizedText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0152.md#sym-151702)

<a id="sym-151779"></a>

## SNamingTokensEditableTextBox::UpdateFilters

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 228 · prototype

```
void SNamingTokensEditableTextBox::UpdateFilters() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151703)

Комментарий исходника

```
Check for type text and update filters if needed.
```

<a id="sym-151780"></a>

## SNamingTokensEditableTextBox::OpenOrCloseSuggestionDropdown

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 243 · prototype

```
void SNamingTokensEditableTextBox::OpenOrCloseSuggestionDropdown() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151704)

Комментарий исходника

```
Opens or closes the dropdown based on cursor status.
```

<a id="sym-151781"></a>

## SNamingTokensEditableTextBox::OpenOrCloseSuggestionDropdownNextTick

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 245 · prototype

```
void SNamingTokensEditableTextBox::OpenOrCloseSuggestionDropdownNextTick() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151705)

Комментарий исходника

```
Opens or closes the suggestion drop down on the next tick, providing a request hasn't already been made.
```

<a id="sym-151782"></a>

## SNamingTokensEditableTextBox::OpenSuggestionDropdown

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 248 · prototype

```
void SNamingTokensEditableTextBox::OpenSuggestionDropdown() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151707)

Комментарий исходника

```
Trigger the suggestion process.
```

<a id="sym-151783"></a>

## SNamingTokensEditableTextBox::CloseSuggestionDropdown

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 250 · prototype

```
void SNamingTokensEditableTextBox::CloseSuggestionDropdown() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151708)

Комментарий исходника

```
Close the suggestion window.
```

<a id="sym-151784"></a>

## SNamingTokensEditableTextBox::GetCurrentCursorTokenData

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 253 · prototype

```
TSharedPtr<FCursorTokenData> SNamingTokensEditableTextBox::GetCurrentCursorTokenData() const
```

Комментарий исходника

```
Retrieve information about the current token where the cursor is.
```

<a id="sym-151785"></a>

## SNamingTokensEditableTextBox::OnGetDropdownContent

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 256 · prototype

```
TSharedRef<SWidget> SNamingTokensEditableTextBox::OnGetDropdownContent()
```

[Разбор связанной реализации](symbols-0152.md#sym-151710)

Комментарий исходника

```
Create the dropdown content for filtering naming tokens.
```

<a id="sym-151786"></a>

## SNamingTokensEditableTextBox::OnEditableTextKeyChar

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 259 · prototype

```
FReply SNamingTokensEditableTextBox::OnEditableTextKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151711)

Комментарий исходника

```
When our editable text has a character typed.
```

<a id="sym-151787"></a>

## SNamingTokensEditableTextBox::OnEditableTextKeyDown

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 262 · prototype

```
FReply SNamingTokensEditableTextBox::OnEditableTextKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151712)

Комментарий исходника

```
When editable text has a key pressed.
```

<a id="sym-151788"></a>

## SNamingTokensEditableTextBox::OnEditableTextCursorMoved

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 265 · prototype

```
void SNamingTokensEditableTextBox::OnEditableTextCursorMoved(const FTextLocation & NewCursorPosition)
```

[Разбор связанной реализации](symbols-0152.md#sym-151713)

Комментарий исходника

```
User has moved the text cursor.
```

<a id="sym-151789"></a>

## SNamingTokensEditableTextBox::OnSuggestionSelected

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 268 · prototype

```
void SNamingTokensEditableTextBox::OnSuggestionSelected(TSharedPtr<FNamingTokenDataTreeItem> SelectedItem) const
```

[Разбор связанной реализации](symbols-0152.md#sym-151714)

Комментарий исходника

```
When a dropdown suggestion has been selected.
```

<a id="sym-151790"></a>

## SNamingTokensEditableTextBox::OnSuggestionCommitted

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 271 · prototype

```
void SNamingTokensEditableTextBox::OnSuggestionCommitted(TSharedPtr<FNamingTokenDataTreeItem> SelectedItem)
```

[Разбор связанной реализации](symbols-0152.md#sym-151715)

Комментарий исходника

```
Called when the user commits a suggestion (single click, double click, Enter, or Tab).
```

<a id="sym-151791"></a>

## SNamingTokensEditableTextBox::OnSuggestionDropdownReceivedFocus

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 274 · prototype

```
void SNamingTokensEditableTextBox::OnSuggestionDropdownReceivedFocus() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151716)

Комментарий исходника

```
Called if the suggestion box has received focus.
```

<a id="sym-151792"></a>

## SNamingTokensEditableTextBox::GetUnresolvedTokenWarningTooltip

Plugins/Developer/NamingTokens/Source/NamingTokensUI/Public/SNamingTokensEditableTextBox.h, строка 277 · prototype

```
FText SNamingTokensEditableTextBox::GetUnresolvedTokenWarningTooltip() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151681)

Комментарий исходника

```
Builds the tooltip shown on the unresolved token warning icon
```

<a id="sym-151793"></a>

## UNamingTokensFactory::UNamingTokensFactory

Plugins/Developer/NamingTokens/Source/NamingTokensUncookedOnly/Private/NamingTokensFactory.cpp, строка 15 · function

```
UNamingTokensFactory::UNamingTokensFactory()
```

AST · строки 15–21

```
17 Записывает в SupportedClass значение UNamingTokens::StaticClass()
19 Записывает в bCreateNew значение true
20 Записывает в bEditAfterNew значение true
```

<a id="sym-151794"></a>

## UNamingTokensFactory::FactoryCreateNew

Plugins/Developer/NamingTokens/Source/NamingTokensUncookedOnly/Private/NamingTokensFactory.cpp, строка 23 · function

```
UObject * UNamingTokensFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–39

```
26 Объявляет — UClass* ParentClass = SupportedClass;
27 Вызывает check(InClass->IsChildOf(ParentClass))
29 Объявляет — UBlueprint* NewBP = FKismetEditorUtilities::CreateBlueprint( ParentClass, InParent, InName, BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass() );
38 Возвращает NewBP
```

<a id="sym-151795"></a>

## UNamingTokensFactory::UNamingTokensFactory

Plugins/Developer/NamingTokens/Source/NamingTokensUncookedOnly/Private/NamingTokensFactory.h, строка 16 · prototype

```
UNamingTokensFactory::UNamingTokensFactory()
```

[Разбор связанной реализации](symbols-0152.md#sym-151793)

<a id="sym-151796"></a>

## UNamingTokensFactory::FactoryCreateNew

Plugins/Developer/NamingTokens/Source/NamingTokensUncookedOnly/Private/NamingTokensFactory.h, строка 18 · prototype

```
UObject * UNamingTokensFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0152.md#sym-151794)

<a id="sym-151797"></a>

## FNamingTokensUncookedOnlyModule::StartupModule

Plugins/Developer/NamingTokens/Source/NamingTokensUncookedOnly/Private/NamingTokensUncookedOnlyModule.cpp, строка 11 · function

```
void FNamingTokensUncookedOnlyModule::StartupModule()
```

AST · строки 11–15

```
13 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
14 Записывает в AssetAddedHandle значение AssetRegistry.OnAssetAdded().AddRaw(this, &FNamingTokensUncookedOnlyModule::OnAssetAdded)
```

<a id="sym-151798"></a>

## FNamingTokensUncookedOnlyModule::ShutdownModule

Plugins/Developer/NamingTokens/Source/NamingTokensUncookedOnly/Private/NamingTokensUncookedOnlyModule.cpp, строка 17 · function

```
void FNamingTokensUncookedOnlyModule::ShutdownModule()
```

AST · строки 17–24

```
19 Если (FModuleManager::Get().IsModuleLoaded("AssetRegistry"))
21   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
22   Вызывает AssetRegistry.OnAssetAdded().Remove(AssetAddedHandle)
```

<a id="sym-151799"></a>

## FNamingTokensUncookedOnlyModule::OnAssetAdded

Plugins/Developer/NamingTokens/Source/NamingTokensUncookedOnly/Private/NamingTokensUncookedOnlyModule.cpp, строка 26 · function

```
void FNamingTokensUncookedOnlyModule::OnAssetAdded(const FAssetData & InAssetData)
```

AST · строки 26–58

```
33 Если ((InAssetData.IsValid() && !InAssetData.IsRedirector() && !InAssetData.HasAnyPackageFlags(PKG_Cooked) && InAssetData.IsAssetLoaded()) && (InAssetData.AssetClassPath == UBlueprint::StaticClass()->GetClassPathName() || InAssetData.AssetClassPath == UEditorUtilityBlueprint::StaticClass()->GetClassPathName()))
37   Объявляет — FString NativeParentPathStr;
38   Если (!InAssetData.GetTagValue(FBlueprintTags::NativeParentClassPath, NativeParentPathStr))
40     Завершает вызов без значения
42   Объявляет — const FSoftClassPath NativeParentPath(NativeParentPathStr);
43   Объявляет — const UClass* NativeParentClass = NativeParentPath.ResolveClass();
44   Если (!NativeParentClass)
46     Записывает в NativeParentClass значение NativeParentPath.TryLoadClass<UObject>()
49   Если (NativeParentClass && NativeParentClass->IsChildOf(UNamingTokens::StaticClass()))
51     Объявляет — UBlueprint* Blueprint = CastChecked<UBlueprint>(InAssetData.GetAsset());
52     Если (Blueprint->bIsNewlyCreated)
54       Вызывает UE::NamingTokens::Utils::UncookedOnly::Private::SetupInitialBlueprint(Blueprint)
```

<a id="sym-151800"></a>

## FNamingTokensUncookedOnlyModule::StartupModule

Plugins/Developer/NamingTokens/Source/NamingTokensUncookedOnly/Private/NamingTokensUncookedOnlyModule.h, строка 13 · prototype

```
void FNamingTokensUncookedOnlyModule::StartupModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151797)

<a id="sym-151801"></a>

## FNamingTokensUncookedOnlyModule::ShutdownModule

Plugins/Developer/NamingTokens/Source/NamingTokensUncookedOnly/Private/NamingTokensUncookedOnlyModule.h, строка 14 · prototype

```
void FNamingTokensUncookedOnlyModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151798)

<a id="sym-151802"></a>

## FNamingTokensUncookedOnlyModule::OnAssetAdded

Plugins/Developer/NamingTokens/Source/NamingTokensUncookedOnly/Private/NamingTokensUncookedOnlyModule.h, строка 17 · prototype

```
void FNamingTokensUncookedOnlyModule::OnAssetAdded(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0152.md#sym-151799)

<a id="sym-151803"></a>

## UE::NamingTokens::Utils::UncookedOnly::Private::SetupInitialBlueprint

Plugins/Developer/NamingTokens/Source/NamingTokensUncookedOnly/Private/Utils/NamingTokensUncookedOnlyUtils.cpp, строка 11 · function

```
void UE::NamingTokens::Utils::UncookedOnly::Private::SetupInitialBlueprint(UBlueprint * InBlueprint)
```

Границы Ctags · строки 11–41

```
13 Объявляет — const UBlueprintEditorSettings* Settings = GetDefault<UBlueprintEditorSettings>();
14 Если (Settings && Settings->bSpawnDefaultBlueprintNodes)
17   Объявляет — int32 NodePositionY = 0;
19   Объявляет — UEdGraph* EventGraph = FindObject<UEdGraph>(InBlueprint, *(UEdGraphSchema_K2::GN_EventGraph.ToString()));
20   Вызывает check(EventGraph)
22   Если (UK2Node_Event* OnPreEvaluateNode = FKismetEditorUtilities::AddDefaultEventNode(InBlueprint, EventGraph, UNamingTokens::GetOnPreEvaluateFunctionName(), UNamingTokens::StaticClass(), NodePositionY))
27     Объявляет — const UFunction* Function = UNamingTokens::StaticClass()->FindFunctionByName(UNamingTokens::GetOnPreEvaluateFunctionName());
28     Вызывает check(Function)
29     Записывает в OnPreEvaluateNode->NodeComment значение Function->GetToolTipText().ToString()
31   Если (UK2Node_Event* OnPostEvaluateNode = FKismetEditorUtilities::AddDefaultEventNode(InBlueprint, EventGraph, UNamingTokens::GetOnPostEvaluateFunctionName(), UNamingTokens::StaticClass(), NodePositionY))
36     Объявляет — const UFunction* Function = UNamingTokens::StaticClass()->FindFunctionByName(UNamingTokens::GetOnPostEvaluateFunctionName());
37     Вызывает check(Function)
38     Записывает в OnPostEvaluateNode->NodeComment значение Function->GetToolTipText().ToString()
```

<a id="sym-151804"></a>

## UE::NamingTokens::Utils::UncookedOnly::Private::SetupInitialBlueprint

Plugins/Developer/NamingTokens/Source/NamingTokensUncookedOnly/Private/Utils/NamingTokensUncookedOnlyUtils.h, строка 10 · prototype

```
void UE::NamingTokens::Utils::UncookedOnly::Private::SetupInitialBlueprint(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0152.md#sym-151803)

Комментарий исходника

```
Configure a new blueprint for Naming Token use.
```

<a id="sym-151805"></a>

## IMPLEMENT_MODULE

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FNullSourceCodeAccessModule,NullSourceCodeAccess)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-151806"></a>

## FNullSourceCodeAccessModule::StartupModule

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessModule.cpp, строка 9 · function

```
void FNullSourceCodeAccessModule::StartupModule()
```

AST · строки 9–13

```
12 Вызывает IModularFeatures::Get().RegisterModularFeature(TEXT("SourceCodeAccessor"), &NullSourceCodeAccessor )
```

<a id="sym-151807"></a>

## FNullSourceCodeAccessModule::ShutdownModule

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessModule.cpp, строка 15 · function

```
void FNullSourceCodeAccessModule::ShutdownModule()
```

AST · строки 15–19

```
18 Вызывает IModularFeatures::Get().UnregisterModularFeature(TEXT("SourceCodeAccessor"), &NullSourceCodeAccessor)
```

<a id="sym-151808"></a>

## FNullSourceCodeAccessModule::GetAccessor

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessModule.cpp, строка 21 · function

```
FNullSourceCodeAccessor & FNullSourceCodeAccessModule::GetAccessor()
```

Границы Ctags · строки 21–24

```
23 Возвращает NullSourceCodeAccessor
```

<a id="sym-151809"></a>

## FNullSourceCodeAccessModule::StartupModule

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessModule.h, строка 12 · prototype

```
void FNullSourceCodeAccessModule::StartupModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151806)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-151810"></a>

## FNullSourceCodeAccessModule::ShutdownModule

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessModule.h, строка 13 · prototype

```
void FNullSourceCodeAccessModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151807)

<a id="sym-151811"></a>

## FNullSourceCodeAccessModule::GetAccessor

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessModule.h, строка 14 · prototype

```
FNullSourceCodeAccessor & FNullSourceCodeAccessModule::GetAccessor()
```

[Разбор связанной реализации](symbols-0152.md#sym-151808)

<a id="sym-151812"></a>

## FNullSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.cpp, строка 9 · function

```
bool FNullSourceCodeAccessor::CanAccessSourceCode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9–13

```
12 Возвращает true
```

<a id="sym-151813"></a>

## FNullSourceCodeAccessor::GetFName

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.cpp, строка 15 · function

```
FName FNullSourceCodeAccessor::GetFName() const
```

Возвращает результат FName с аргументами "NullSourceCodeAccessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FName("NullSourceCodeAccessor")
```

<a id="sym-151814"></a>

## FNullSourceCodeAccessor::GetNameText

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.cpp, строка 20 · function

```
FText FNullSourceCodeAccessor::GetNameText() const
```

Возвращает результат LOCTEXT с аргументами "NullDisplayName", "Null Source Code Access". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("NullDisplayName", "Null Source Code Access")
```

<a id="sym-151815"></a>

## FNullSourceCodeAccessor::GetDescriptionText

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.cpp, строка 25 · function

```
FText FNullSourceCodeAccessor::GetDescriptionText() const
```

Возвращает результат LOCTEXT с аргументами "NullDisplayDesc", "Create a c++ project without an IDE installed.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("NullDisplayDesc", "Create a c++ project without an IDE installed.")
```

<a id="sym-151816"></a>

## FNullSourceCodeAccessor::OpenSolution

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.cpp, строка 30 · function

```
bool FNullSourceCodeAccessor::OpenSolution()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-151817"></a>

## FNullSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.cpp, строка 35 · function

```
bool FNullSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

AST · строки 35–41

```
37 Объявляет — FString Path = FPaths::GetPath(InSolutionPath);
38 Вызывает FPlatformProcess::ExploreFolder(*Path)
40 Возвращает true
```

<a id="sym-151818"></a>

## FNullSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.cpp, строка 43 · function

```
bool FNullSourceCodeAccessor::DoesSolutionExist() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-151819"></a>

## FNullSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.cpp, строка 48 · function

```
bool FNullSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–51

```
50 Возвращает false
```

<a id="sym-151820"></a>

## FNullSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.cpp, строка 53 · function

```
bool FNullSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–56

```
55 Возвращает false
```

<a id="sym-151821"></a>

## FNullSourceCodeAccessor::AddSourceFiles

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.cpp, строка 58 · function

```
bool FNullSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-151822"></a>

## FNullSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.cpp, строка 63 · function

```
bool FNullSourceCodeAccessor::SaveAllOpenDocuments() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–66

```
65 Возвращает false
```

<a id="sym-151823"></a>

## FNullSourceCodeAccessor::Tick

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.cpp, строка 68 · function

```
void FNullSourceCodeAccessor::Tick(const float DeltaTime)
```

AST · строки 68–71

```
69 Пустое тело функции.
```

<a id="sym-151824"></a>

## FNullSourceCodeAccessor::RefreshAvailability

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.h, строка 11 · function

```
void FNullSourceCodeAccessor::RefreshAvailability()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-151825"></a>

## FNullSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.h, строка 12 · prototype

```
bool FNullSourceCodeAccessor::CanAccessSourceCode() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151812)

<a id="sym-151826"></a>

## FNullSourceCodeAccessor::GetFName

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.h, строка 13 · prototype

```
FName FNullSourceCodeAccessor::GetFName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151813)

<a id="sym-151827"></a>

## FNullSourceCodeAccessor::GetNameText

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.h, строка 14 · prototype

```
FText FNullSourceCodeAccessor::GetNameText() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151814)

<a id="sym-151828"></a>

## FNullSourceCodeAccessor::GetDescriptionText

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.h, строка 15 · prototype

```
FText FNullSourceCodeAccessor::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151815)

<a id="sym-151829"></a>

## FNullSourceCodeAccessor::OpenSolution

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.h, строка 16 · prototype

```
bool FNullSourceCodeAccessor::OpenSolution()
```

[Разбор связанной реализации](symbols-0152.md#sym-151816)

<a id="sym-151830"></a>

## FNullSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.h, строка 17 · prototype

```
bool FNullSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

[Разбор связанной реализации](symbols-0152.md#sym-151817)

<a id="sym-151831"></a>

## FNullSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.h, строка 18 · prototype

```
bool FNullSourceCodeAccessor::DoesSolutionExist() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151818)

<a id="sym-151832"></a>

## FNullSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.h, строка 19 · prototype

```
bool FNullSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber=0)
```

[Разбор связанной реализации](symbols-0152.md#sym-151819)

<a id="sym-151833"></a>

## FNullSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.h, строка 20 · prototype

```
bool FNullSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

[Разбор связанной реализации](symbols-0152.md#sym-151820)

<a id="sym-151834"></a>

## FNullSourceCodeAccessor::AddSourceFiles

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.h, строка 21 · prototype

```
bool FNullSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

[Разбор связанной реализации](symbols-0152.md#sym-151821)

<a id="sym-151835"></a>

## FNullSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.h, строка 22 · prototype

```
bool FNullSourceCodeAccessor::SaveAllOpenDocuments() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151822)

<a id="sym-151836"></a>

## FNullSourceCodeAccessor::Tick

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/Private/NullSourceCodeAccessor.h, строка 23 · prototype

```
void FNullSourceCodeAccessor::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0152.md#sym-151823)

<a id="sym-151837"></a>

## IOneSkyLocalizationServiceWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/IOneSkyLocalizationServiceWorker.h, строка 13 · prototype

```
FName IOneSkyLocalizationServiceWorker::GetName() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-151838"></a>

## IOneSkyLocalizationServiceWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/IOneSkyLocalizationServiceWorker.h, строка 18 · prototype

```
bool IOneSkyLocalizationServiceWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-151839"></a>

## IOneSkyLocalizationServiceWorker::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/IOneSkyLocalizationServiceWorker.h, строка 24 · prototype

```
bool IOneSkyLocalizationServiceWorker::UpdateStates() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-151840"></a>

## FOneSkyConnection::FOneSkyConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.cpp, строка 10 · function

```
FOneSkyConnection::FOneSkyConnection(const FOneSkyConnectionInfo & InConnectionInfo)
```

AST · строки 10–14

```
11 Инициализирует — : bEstablishedConnection(false)
13 Вызывает EstablishConnection(InConnectionInfo)
```

<a id="sym-151841"></a>

## FOneSkyConnection::~FOneSkyConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.cpp, строка 16 · function

```
FOneSkyConnection::~FOneSkyConnection()
```

Передаёт управление Disconnect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает Disconnect()
```

<a id="sym-151842"></a>

## FOneSkyConnection::IsValidConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.cpp, строка 21 · function

```
bool FOneSkyConnection::IsValidConnection()
```

AST · строки 21–24

```
23 Возвращает bEstablishedConnection
```

<a id="sym-151843"></a>

## FOneSkyConnection::Disconnect

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.cpp, строка 26 · function

```
void FOneSkyConnection::Disconnect()
```

AST · строки 26–29

```
27 Пустое тело функции.
```

<a id="sym-151844"></a>

## FOneSkyConnection::EstablishConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.cpp, строка 31 · function

```
bool FOneSkyConnection::EstablishConnection(const FOneSkyConnectionInfo & InConnectionInfo)
```

AST · строки 31–39

```
34 Записывает в bEstablishedConnection значение true
36 Вызывает UE_LOGF(LogLocalizationService, Verbose, "OneSky connection created: %ls", *InConnectionInfo.Name)
38 Возвращает bEstablishedConnection
```

<a id="sym-151845"></a>

## FScopedOneSkyConnection::FScopedOneSkyConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.cpp, строка 41 · function

```
FScopedOneSkyConnection::FScopedOneSkyConnection(const class FOneSkyLocalizationServiceCommand & InCommand)
```

AST · строки 41–46

```
42 Инициализирует — : Connection(NULL) , Concurrency(InCommand.Concurrency)
45 Вызывает Initialize(InCommand.ConnectionInfo)
```

<a id="sym-151846"></a>

## FScopedOneSkyConnection::FScopedOneSkyConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.cpp, строка 48 · function

```
FScopedOneSkyConnection::FScopedOneSkyConnection(ELocalizationServiceOperationConcurrency::Type InConcurrency,const FOneSkyConnectionInfo & InConnectionInfo)
```

AST · строки 48–53

```
49 Инициализирует — : Connection(NULL) , Concurrency(InConcurrency)
52 Вызывает Initialize(InConnectionInfo)
```

<a id="sym-151847"></a>

## FScopedOneSkyConnection::Initialize

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.cpp, строка 55 · function

```
void FScopedOneSkyConnection::Initialize(const FOneSkyConnectionInfo & InConnectionInfo)
```

AST · строки 55–77

```
57 Если (Concurrency == ELocalizationServiceOperationConcurrency::Synchronous)
61   Объявляет — FOneSkyLocalizationServiceModule& OneSkyLocalizationService = FModuleManager::LoadModuleChecked<FOneSkyLocalizationServiceModule>("OneSkyLocalizationService");
62   Если ( OneSkyLocalizationService.GetProvider().EstablishPersistentConnection() )
64     Записывает в Connection значение OneSkyLocalizationService.GetProvider().GetPersistentConnection()
67 Иначе
71   Объявляет — FOneSkyConnection* NewConnection = new FOneSkyConnection(InConnectionInfo);
72   Если ( NewConnection->IsValidConnection() )
74     Записывает в Connection значение NewConnection
```

<a id="sym-151848"></a>

## FScopedOneSkyConnection::~FScopedOneSkyConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.cpp, строка 79 · function

```
FScopedOneSkyConnection::~FScopedOneSkyConnection()
```

AST · строки 79–92

```
81 Если (Connection != NULL)
83   Если (Concurrency == ELocalizationServiceOperationConcurrency::Asynchronous)
86     Вызывает Connection->Disconnect()
87     Операция — delete Connection
90   Записывает в Connection значение NULL
```

<a id="sym-151849"></a>

## FOneSkyConnection::FOneSkyConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.h, строка 14 · prototype

```
FOneSkyConnection::FOneSkyConnection(const FOneSkyConnectionInfo & InConnectionInfo)
```

[Разбор связанной реализации](symbols-0152.md#sym-151840)

<a id="sym-151850"></a>

## FOneSkyConnection::~FOneSkyConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.h, строка 16 · prototype

```
FOneSkyConnection::~FOneSkyConnection()
```

[Разбор связанной реализации](symbols-0152.md#sym-151841)

Комментарий исходника

```
API Specific close of localization service project
```

<a id="sym-151851"></a>

## FOneSkyConnection::IsValidConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.h, строка 20 · prototype

```
bool FOneSkyConnection::IsValidConnection()
```

[Разбор связанной реализации](symbols-0152.md#sym-151842)

Комментарий исходника

```
Returns true if connection is currently active
```

<a id="sym-151852"></a>

## FOneSkyConnection::Disconnect

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.h, строка 23 · prototype

```
void FOneSkyConnection::Disconnect()
```

[Разбор связанной реализации](symbols-0152.md#sym-151843)

Комментарий исходника

```
If the connection is valid, disconnect from the server
```

<a id="sym-151853"></a>

## FOneSkyConnection::EstablishConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.h, строка 29 · prototype

```
bool FOneSkyConnection::EstablishConnection(const FOneSkyConnectionInfo & InConnectionInfo)
```

[Разбор связанной реализации](symbols-0152.md#sym-151844)

Комментарий исходника

```
Make a valid connection if possible
@param InConnectionInfo		Connection credentials
```

<a id="sym-151854"></a>

## FScopedOneSkyConnection::FScopedOneSkyConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.h, строка 49 · prototype

```
FScopedOneSkyConnection::FScopedOneSkyConnection(const class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151845)

Комментарий исходника

```
Constructor - establish a connection.
The concurrency of the passed in command determines whether the persistent connection is 
used or another connection is established (connections cannot safely be used across different
threads).
```

<a id="sym-151855"></a>

## FScopedOneSkyConnection::FScopedOneSkyConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.h, строка 56 · prototype

```
FScopedOneSkyConnection::FScopedOneSkyConnection(ELocalizationServiceOperationConcurrency::Type InConcurrency,const FOneSkyConnectionInfo & InConnectionInfo)
```

[Разбор связанной реализации](symbols-0152.md#sym-151846)

Комментарий исходника

```
Constructor - establish a connection.
The concurrency passed in determines whether the persistent connection is used or another 
connection is established (connections cannot safely be used across different threads).
```

<a id="sym-151856"></a>

## FScopedOneSkyConnection::~FScopedOneSkyConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.h, строка 61 · prototype

```
FScopedOneSkyConnection::~FScopedOneSkyConnection()
```

[Разбор связанной реализации](symbols-0152.md#sym-151848)

Комментарий исходника

```
Destructor - disconnect if this is a temporary connection
```

<a id="sym-151857"></a>

## FScopedOneSkyConnection::GetConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.h, строка 64 · function

```
FOneSkyConnection & FScopedOneSkyConnection::GetConnection() const
```

Границы Ctags · строки 64–67

```
66 Возвращает *Connection
```

<a id="sym-151858"></a>

## FScopedOneSkyConnection::IsValid

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.h, строка 70 · function

```
bool FScopedOneSkyConnection::IsValid() const
```

Результат определяет оператор != для левого операнда Connection и правого операнда NULL.

AST · строки 70–73

```
72 Возвращает Connection != NULL
```

<a id="sym-151859"></a>

## FScopedOneSkyConnection::Initialize

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyConnection.h, строка 77 · prototype

```
void FScopedOneSkyConnection::Initialize(const FOneSkyConnectionInfo & InConnectionInfo)
```

[Разбор связанной реализации](symbols-0152.md#sym-151847)

Комментарий исходника

```
Set up the connection
```

<a id="sym-151860"></a>

## FOneSkyLocalizationServiceCommand::FOneSkyLocalizationServiceCommand

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceCommand.cpp, строка 6 · function

```
FOneSkyLocalizationServiceCommand::FOneSkyLocalizationServiceCommand(const TSharedRef<class ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation,const TSharedRef<class IOneSkyLocalizationServiceWorker,ESPMode::ThreadSafe> & InWorker,const FLocalizationServiceOperationComplete & InOperationCompleteDelegate)
```

AST · строки 6–21

```
7 Инициализирует — : Operation(InOperation) , Worker(InWorker) , OperationCompleteDelegate(InOperationCompleteDelegate) , bExecuteProcessed(0) , bCancelled(0) , bCommandSuccessful(false) , bConnectionDropped(false) , bAutoDelete(true) , Concurrency(ELocalizationServiceOperationConcurrency::Synchronous)
18 Вызывает check(IsInGameThread())
19 Объявляет — FOneSkyLocalizationServiceModule& OneSkyLocalizationService = FModuleManager::LoadModuleChecked<FOneSkyLocalizationServiceModule>( "OneSkyLocalizationService" );
20 Записывает в ConnectionInfo значение OneSkyLocalizationService.AccessSettings().GetConnectionInfo()
```

<a id="sym-151861"></a>

## FOneSkyLocalizationServiceCommand::DoWork

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceCommand.cpp, строка 23 · function

```
bool FOneSkyLocalizationServiceCommand::DoWork()
```

AST · строки 23–42

```
25 Записывает в bCommandSuccessful значение Worker->Execute(*this)
30 Цикл с условием — while (!bExecuteProcessed)
32   Вызывает FPlatformProcess::Sleep(0.01f)
35   Если (IsEngineExitRequested())
37     Вызывает Abandon()
41 Возвращает bCommandSuccessful
```

<a id="sym-151862"></a>

## FOneSkyLocalizationServiceCommand::Abandon

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceCommand.cpp, строка 44 · function

```
void FOneSkyLocalizationServiceCommand::Abandon()
```

Передаёт управление FPlatformAtomics::InterlockedExchange с аргументами &bExecuteProcessed, 1. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает FPlatformAtomics::InterlockedExchange(&bExecuteProcessed, 1)
```

<a id="sym-151863"></a>

## FOneSkyLocalizationServiceCommand::DoThreadedWork

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceCommand.cpp, строка 49 · function

```
void FOneSkyLocalizationServiceCommand::DoThreadedWork()
```

AST · строки 49–53

```
51 Записывает в Concurrency значение ELocalizationServiceOperationConcurrency::Asynchronous
52 Вызывает DoWork()
```

<a id="sym-151864"></a>

## FOneSkyLocalizationServiceCommand::Cancel

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceCommand.cpp, строка 55 · function

```
void FOneSkyLocalizationServiceCommand::Cancel()
```

Передаёт управление FPlatformAtomics::InterlockedExchange с аргументами &bCancelled, 1. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает FPlatformAtomics::InterlockedExchange(&bCancelled, 1)
```

<a id="sym-151865"></a>

## FOneSkyLocalizationServiceCommand::IsCanceled

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceCommand.cpp, строка 60 · function

```
bool FOneSkyLocalizationServiceCommand::IsCanceled() const
```

Результат определяет оператор != для левого операнда bCancelled и правого операнда 0.

AST · строки 60–63

```
62 Возвращает bCancelled != 0
```

<a id="sym-151866"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceCommand.h, строка 9 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnIsCancelled)
```

Явное объявление · строки 9–9

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsCancelled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-151867"></a>

## FOneSkyLocalizationServiceCommand::FOneSkyLocalizationServiceCommand

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceCommand.h, строка 18 · prototype

```
FOneSkyLocalizationServiceCommand::FOneSkyLocalizationServiceCommand(const TSharedRef<class ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation,const TSharedRef<class IOneSkyLocalizationServiceWorker,ESPMode::ThreadSafe> & InWorker,const FLocalizationServiceOperationComplete & InOperationCompleteDelegate=FLocalizationServiceOperationComplete ())
```

[Разбор связанной реализации](symbols-0152.md#sym-151860)

<a id="sym-151868"></a>

## FOneSkyLocalizationServiceCommand::DoWork

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceCommand.h, строка 24 · prototype

```
bool FOneSkyLocalizationServiceCommand::DoWork()
```

[Разбор связанной реализации](symbols-0152.md#sym-151861)

Комментарий исходника

```
This is where the real thread work is done. All work that is done for
this queued object should be done from within the call to this function.
```

<a id="sym-151869"></a>

## FOneSkyLocalizationServiceCommand::Abandon

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceCommand.h, строка 32 · prototype

```
void FOneSkyLocalizationServiceCommand::Abandon()
```

[Разбор связанной реализации](symbols-0152.md#sym-151862)

Комментарий исходника

```
Tells the queued work that it is being abandoned so that it can do
per object clean up as needed. This will only be called if it is being
abandoned before completion. NOTE: This requires the object to delete
itself using whatever heap it was allocated in.
```

<a id="sym-151870"></a>

## FOneSkyLocalizationServiceCommand::DoThreadedWork

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceCommand.h, строка 38 · prototype

```
void FOneSkyLocalizationServiceCommand::DoThreadedWork()
```

[Разбор связанной реализации](symbols-0152.md#sym-151863)

Комментарий исходника

```
This method is also used to tell the object to cleanup but not before
the object has finished it's work.
```

<a id="sym-151871"></a>

## FOneSkyLocalizationServiceCommand::Cancel

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceCommand.h, строка 41 · prototype

```
void FOneSkyLocalizationServiceCommand::Cancel()
```

[Разбор связанной реализации](symbols-0152.md#sym-151864)

Комментарий исходника

```
Attempt to cancel the operation
```

<a id="sym-151872"></a>

## FOneSkyLocalizationServiceCommand::IsCanceled

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceCommand.h, строка 44 · prototype

```
bool FOneSkyLocalizationServiceCommand::IsCanceled() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151865)

Комментарий исходника

```
Is the operation canceled?
```

<a id="sym-151873"></a>

## CreateWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceModule.cpp, строка 11 · function

```
TSharedRef<IOneSkyLocalizationServiceWorker,ESPMode::ThreadSafe> CreateWorker()
```

AST · строки 11–14

```
13 Возвращает MakeShareable( new Type() )
```

<a id="sym-151874"></a>

## FOneSkyLocalizationServiceModule::StartupModule

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceModule.cpp, строка 16 · function

```
void FOneSkyLocalizationServiceModule::StartupModule()
```

AST · строки 16–56

```
21 Вызывает OneSkyLocalizationServiceProvider.RegisterWorker("ListProjectGroups", FGetOneSkyLocalizationServiceWorker::CreateStatic(&CreateWorker<FOneSkyListProjectGroupsWorker>))
22 Вызывает OneSkyLocalizationServiceProvider.RegisterWorker("ShowProjectGroup", FGetOneSkyLocalizationServiceWorker::CreateStatic(&CreateWorker<FOneSkyShowProjectGroupWorker>))
23 Вызывает OneSkyLocalizationServiceProvider.RegisterWorker("CreateProjectGroup", FGetOneSkyLocalizationServiceWorker::CreateStatic(&CreateWorker<FOneSkyCreateProjectGroupWorker>))
24 Вызывает OneSkyLocalizationServiceProvider.RegisterWorker("ListProjectGroupLanguages", FGetOneSkyLocalizationServiceWorker::CreateStatic(&CreateWorker<FOneSkyListProjectGroupLanguagesWorker>))
27 Вызывает OneSkyLocalizationServiceProvider.RegisterWorker("ListProjectsInGroup", FGetOneSkyLocalizationServiceWorker::CreateStatic(&CreateWorker<FOneSkyListProjectsInGroupWorker>))
28 Вызывает OneSkyLocalizationServiceProvider.RegisterWorker("ShowProject", FGetOneSkyLocalizationServiceWorker::CreateStatic(&CreateWorker<FOneSkyShowProjectWorker>))
29 Вызывает OneSkyLocalizationServiceProvider.RegisterWorker("CreateProject", FGetOneSkyLocalizationServiceWorker::CreateStatic(&CreateWorker<FOneSkyCreateProjectWorker>))
30 Вызывает OneSkyLocalizationServiceProvider.RegisterWorker("ListProjectLanguages", FGetOneSkyLocalizationServiceWorker::CreateStatic(&CreateWorker<FOneSkyListProjectLanguagesWorker>))
33 Вызывает OneSkyLocalizationServiceProvider.RegisterWorker("TranslationStatus", FGetOneSkyLocalizationServiceWorker::CreateStatic(&CreateWorker<FOneSkyTranslationStatusWorker>))
34 Вызывает OneSkyLocalizationServiceProvider.RegisterWorker("DownloadLocalizationTargetFile", FGetOneSkyLocalizationServiceWorker::CreateStatic(&CreateWorker<FOneSkyTranslationExportWorker>))
37 Вызывает OneSkyLocalizationServiceProvider.RegisterWorker("ListUploadedFiles", FGetOneSkyLocalizationServiceWorker::CreateStatic(&CreateWorker<FOneSkyListUploadedFilesWorker>))
38 Вызывает OneSkyLocalizationServiceProvider.RegisterWorker("UploadLocalizationTargetFile", FGetOneSkyLocalizationServiceWorker::CreateStatic(&CreateWorker<FOneSkyUploadFileWorker>))
41 Вызывает OneSkyLocalizationServiceProvider.RegisterWorker("ShowImportTask", FGetOneSkyLocalizationServiceWorker::CreateStatic(&CreateWorker<FOneSkyShowImportTaskWorker>))
44 Вызывает OneSkyLocalizationServiceProvider.RegisterWorker("ListPhraseCollections", FGetOneSkyLocalizationServiceWorker::CreateStatic(&CreateWorker<FOneSkyListPhraseCollectionsWorker>))
52 Вызывает OneSkyLocalizationServiceSettings.LoadSettings()
55 Вызывает IModularFeatures::Get().RegisterModularFeature( "LocalizationService", &OneSkyLocalizationServiceProvider )
```

<a id="sym-151875"></a>

## FOneSkyLocalizationServiceModule::ShutdownModule

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceModule.cpp, строка 58 · function

```
void FOneSkyLocalizationServiceModule::ShutdownModule()
```

AST · строки 58–65

```
61 Вызывает OneSkyLocalizationServiceProvider.Close()
64 Вызывает IModularFeatures::Get().UnregisterModularFeature( "LocalizationService", &OneSkyLocalizationServiceProvider )
```

<a id="sym-151876"></a>

## FOneSkyLocalizationServiceModule::AccessSettings

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceModule.cpp, строка 67 · function

```
FOneSkyLocalizationServiceSettings & FOneSkyLocalizationServiceModule::AccessSettings()
```

Границы Ctags · строки 67–70

```
69 Возвращает OneSkyLocalizationServiceSettings
```

<a id="sym-151877"></a>

## FOneSkyLocalizationServiceModule::SaveSettings

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceModule.cpp, строка 72 · function

```
void FOneSkyLocalizationServiceModule::SaveSettings()
```

AST · строки 72–80

```
74 Если (FApp::IsUnattended() || IsRunningCommandlet())
76   Завершает вызов без значения
79 Вызывает OneSkyLocalizationServiceSettings.SaveSettings()
```

<a id="sym-151878"></a>

## IMPLEMENT_MODULE

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceModule.cpp, строка 82 · prototype

```
IMPLEMENT_MODULE(FOneSkyLocalizationServiceModule,OneSkyLocalizationService)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-151879"></a>

## FOneSkyLocalizationServiceModule::StartupModule

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceModule.h, строка 13 · prototype

```
void FOneSkyLocalizationServiceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151874)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-151880"></a>

## FOneSkyLocalizationServiceModule::ShutdownModule

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceModule.h, строка 14 · prototype

```
void FOneSkyLocalizationServiceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0152.md#sym-151875)

<a id="sym-151881"></a>

## FOneSkyLocalizationServiceModule::AccessSettings

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceModule.h, строка 17 · prototype

```
FOneSkyLocalizationServiceSettings & FOneSkyLocalizationServiceModule::AccessSettings()
```

[Разбор связанной реализации](symbols-0152.md#sym-151876)

Комментарий исходника

```
Access the OneSky Localization service settings
```

<a id="sym-151882"></a>

## FOneSkyLocalizationServiceModule::SaveSettings

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceModule.h, строка 20 · prototype

```
void FOneSkyLocalizationServiceModule::SaveSettings()
```

[Разбор связанной реализации](symbols-0152.md#sym-151877)

Комментарий исходника

```
Save the OneSky Localization service settings
```

<a id="sym-151883"></a>

## FOneSkyLocalizationServiceModule::GetProvider

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceModule.h, строка 23 · function

```
FOneSkyLocalizationServiceProvider & FOneSkyLocalizationServiceModule::GetProvider()
```

Границы Ctags · строки 23–26

```
25 Возвращает OneSkyLocalizationServiceProvider
```

<a id="sym-151884"></a>

## FOneSkyLocalizationServiceModule::Get

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceModule.h, строка 34 · function

```
FOneSkyLocalizationServiceModule & FOneSkyLocalizationServiceModule::Get()
```

Границы Ctags · строки 34–37

```
36 Возвращает FModuleManager::LoadModuleChecked< FOneSkyLocalizationServiceModule >("OneSkyLocalizationService")
```

<a id="sym-151885"></a>

## GetAuthenticationParameters

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 22 · function

```
FString GetAuthenticationParameters(const FOneSkyConnectionInfo & ConnectionInfo)
```

AST · строки 22–30

```
26 Объявляет — FString UtcNowUnixTimeStamp = FString::FromInt(FDateTime::UtcNow().ToUnixTimestamp());
27 Объявляет — FString Hash = FMD5::HashAnsiString(*(UtcNowUnixTimeStamp + ConnectionInfo.ApiSecret));
29 Возвращает "api_key=" + ConnectionInfo.ApiKey + "&dev_hash=" + Hash + "&timestamp=" + UtcNowUnixTimeStamp
```

<a id="sym-151886"></a>

## AddAuthenticationParameters

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 32 · function

```
FString AddAuthenticationParameters(const FOneSkyConnectionInfo & ConnectionInfo,const FString & Url)
```

AST · строки 32–35

```
34 Возвращает Url + "?" + GetAuthenticationParameters(ConnectionInfo)
```

<a id="sym-151887"></a>

## UpdateCachedLocalizationStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 37 · function

```
bool UpdateCachedLocalizationStates(const TMap<FLocalizationServiceTranslationIdentifier,TSharedRef<FOneSkyLocalizationServiceState,ESPMode::ThreadSafe>,FDefaultSetAllocator,FLocalizationServiceTranslationIdentifierKeyFuncs<TSharedRef<FOneSkyLocalizationServiceState,ESPMode::ThreadSafe>>> & InResults)
```

AST · строки 37–49

```
39 Объявляет — FOneSkyLocalizationServiceModule& OneSkyLocalizationService = FOneSkyLocalizationServiceModule::Get();
40 Цикл — for (auto It = InResults.CreateConstIterator(); It; ++It)
42   Объявляет — TSharedRef<FOneSkyLocalizationServiceState, ESPMode::ThreadSafe> State = OneSkyLocalizationService.GetProvider().GetStateInternal(It.Key());
43   Вызывает State->SetState(It.Value()->GetState())
44   Вызывает State->SetTranslation(It.Value()->GetTranslationString())
45   Записывает в State->TimeStamp значение FDateTime::Now()
48 Возвращает InResults.Num() > 0
```

<a id="sym-151888"></a>

## GetFileFormat

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 51 · function

```
FString GetFileFormat(FString FileExtension)
```

AST · строки 51–65

```
53 Если (FileExtension == ".po")
55   Возвращает "GNU_PO"
57 Иначе
57   Если (FileExtension == ".pot")
59     Возвращает "GNU_POT"
61   Иначе
63     Возвращает ""
```

<a id="sym-151889"></a>

## DeserializeResponseToStruct

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 67 · function

```
bool DeserializeResponseToStruct(void * OutStruct,UStruct & TypeInfo,FHttpResponsePtr HttpResponse)
```

AST · строки 67–104

```
69 Объявляет — bool bResult = false;
70 Объявляет — FString ResponseStr = HttpResponse->GetContentAsString();
71 Объявляет — FText ErrorText;
73 Если (HttpResponse.IsValid())
75   Если (EHttpResponseCodes::IsOk(HttpResponse->GetResponseCode()))
79     Объявляет — TArray<uint8> InBytes;
80     Объявляет — FMemoryWriter Writer(InBytes);
81     Вызывает Writer.SetForceUnicode(true)
82     Операция — Writer << ResponseStr
84     Объявляет — FMemoryReader Reader(InBytes);
86     Вызывает Reader.Seek(4)
88     Объявляет — FJsonStructDeserializerBackend Backend(Reader);
90     Записывает в bResult значение FStructDeserializer::Deserialize(OutStruct, TypeInfo, Backend)
92   Иначе
94     Записывает в ErrorText значение FText::Format(LOCTEXT("InvalidResponse", "Invalid response. code={0} error={1}"), FText::FromString(FString::FromInt(HttpResponse->GetResponseCode())), FText::FromString(ResponseStr))
98 Если (!bResult)
100   Вызывает UE_LOGF(LogLocalizationService, Warning, "%ls", *(ErrorText.ToString()))
103 Возвращает bResult
```

<a id="sym-151890"></a>

## FOneSkyConnect::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 106 · function

```
FName FOneSkyConnect::GetName() const
```

AST · строки 106–109

```
108 Возвращает "FOneSkyConnect"
```

<a id="sym-151891"></a>

## FOneSkyConnect::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 111 · function

```
bool FOneSkyConnect::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–117

```
116 Возвращает true
```

<a id="sym-151892"></a>

## FOneSkyListProjectGroupsWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 122 · function

```
bool FOneSkyListProjectGroupsWorker::Execute(FOneSkyLocalizationServiceCommand & InCommand)
```

AST · строки 122–154

```
125 Записывает в Command значение &InCommand
126 Объявляет — TSharedPtr<FOneSkyListProjectGroupsOperation, ESPMode::ThreadSafe> ListProjectGroupsOp = StaticCastSharedRef<FOneSkyListProjectGroupsOperation>(InCommand.Operation);
128 Объявляет — int32 InStartPage = -1;
129 Объявляет — int32 InItemsPerPage = -1;
131 Если (ListProjectGroupsOp.IsValid())
133   Записывает в InStartPage значение ListProjectGroupsOp->GetInStartPage()
134   Записывает в InItemsPerPage значение ListProjectGroupsOp->GetInItemsPerPage()
137 Объявляет — FString Url = AddAuthenticationParameters(InCommand.ConnectionInfo, "https://platform.api.onesky.io/1/project-groups");
138 Если (InStartPage != -1 && InItemsPerPage != -1)
140   Обновляет Url операцией += с FString(TEXT("&page=")) +FString::FromInt(InStartPage) + FString(TEXT("&per_page=")) + FString::FromInt(InItemsPerPage)
143 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
144 Объявляет — FHttpRequestRef HttpRequest = HttpModule.Get().CreateRequest();
147 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOneSkyListProjectGroupsWorker::Query_HttpRequestComplete)
148 Вызывает HttpRequest->SetURL(Url)
149 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
150 Вызывает HttpRequest->SetVerb(TEXT("GET"))
151 Вызывает HttpRequest->ProcessRequest()
153 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-151893"></a>

## FOneSkyListProjectGroupsWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 158 · function

```
void FOneSkyListProjectGroupsWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 158–173

```
160 Объявляет — bool bResult = false;
162 Если (bSucceeded)
164   Объявляет — UScriptStruct& StructType = *(FOneSkyListProjectGroupsResponse::StaticStruct());
165   Записывает в bResult значение DeserializeResponseToStruct(&OutListProjectGroupsResponse, StructType, HttpResponse)
168 Если (Command != nullptr)
170   Записывает в Command->bCommandSuccessful значение bResult
171   Вызывает FPlatformAtomics::InterlockedExchange(&(Command->bExecuteProcessed), 1)
```

<a id="sym-151894"></a>

## FOneSkyListProjectGroupsWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 175 · function

```
FName FOneSkyListProjectGroupsWorker::GetName() const
```

AST · строки 175–178

```
177 Возвращает "ListProjectGroupsWorker"
```

<a id="sym-151895"></a>

## FOneSkyShowProjectGroupWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 185 · function

```
FName FOneSkyShowProjectGroupWorker::GetName() const
```

AST · строки 185–188

```
187 Возвращает "ShowProjectGroupWorker"
```

<a id="sym-151896"></a>

## FOneSkyShowProjectGroupWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 190 · function

```
bool FOneSkyShowProjectGroupWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

AST · строки 190–219

```
193 Записывает в Command значение &InCommand
195 Объявляет — TSharedPtr<FOneSkyShowProjectGroupOperation, ESPMode::ThreadSafe> ShowProjectGroupOp = StaticCastSharedRef<FOneSkyShowProjectGroupOperation>(InCommand.Operation);
197 Объявляет — int32 InProjectGroupId = -1;
199 Если (ShowProjectGroupOp.IsValid())
201   Записывает в InProjectGroupId значение ShowProjectGroupOp->GetInProjectGroupId()
204 Объявляет — FString Url = "https://platform.api.onesky.io/1/project-groups/";
205 Обновляет Url операцией += с FString::FromInt(InProjectGroupId)
206 Записывает в Url значение AddAuthenticationParameters(InCommand.ConnectionInfo, Url)
208 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
209 Объявляет — FHttpRequestRef HttpRequest = HttpModule.Get().CreateRequest();
212 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOneSkyShowProjectGroupWorker::Query_HttpRequestComplete)
213 Вызывает HttpRequest->SetURL(Url)
214 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
215 Вызывает HttpRequest->SetVerb(TEXT("GET"))
216 Вызывает HttpRequest->ProcessRequest()
218 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-151897"></a>

## FOneSkyShowProjectGroupWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 221 · function

```
void FOneSkyShowProjectGroupWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 221–236

```
223 Объявляет — bool bResult = false;
225 Если (bSucceeded)
227   Объявляет — UScriptStruct& StructType = *(FOneSkyShowProjectGroupResponse::StaticStruct());
228   Записывает в bResult значение DeserializeResponseToStruct(&OutShowProjectGroupResponse, StructType, HttpResponse)
231 Если (Command != nullptr)
233   Записывает в Command->bCommandSuccessful значение bResult
234   Вызывает FPlatformAtomics::InterlockedExchange(&(Command->bExecuteProcessed), 1)
```

<a id="sym-151898"></a>

## FOneSkyCreateProjectGroupWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 243 · function

```
FName FOneSkyCreateProjectGroupWorker::GetName() const
```

AST · строки 243–246

```
245 Возвращает "CreateProjectGroupWorker"
```

<a id="sym-151899"></a>

## FOneSkyCreateProjectGroupWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 248 · function

```
bool FOneSkyCreateProjectGroupWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

AST · строки 248–300

```
251 Записывает в Command значение &InCommand
253 Объявляет — TSharedPtr<FOneSkyCreateProjectGroupOperation, ESPMode::ThreadSafe> CreateProjectGroupOp = StaticCastSharedRef<FOneSkyCreateProjectGroupOperation>(InCommand.Operation);
255 Объявляет — FString InProjectGroupName = "";
256 Объявляет — FString InProjectGroupBaseLocale = "";
258 Если (CreateProjectGroupOp.IsValid())
261   Записывает в InProjectGroupName значение FPlatformHttp::UrlEncode(CreateProjectGroupOp->GetInProjectGroupName())
262   Записывает в InProjectGroupBaseLocale значение FPlatformHttp::UrlEncode(CreateProjectGroupOp->GetInProjectGroupBaseLocale())
265 Объявляет — FString Url = "https://platform.api.onesky.io/1/project-groups";
266 Объявляет — FString Parameters = GetAuthenticationParameters(InCommand.ConnectionInfo) + FString(TEXT("&name=")) + InProjectGroupName + FString(TEXT("&locale=")) + InProjectGroupBaseLocale;
267 Обновляет Url операцией += с "?" + Parameters
269 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
270 Объявляет — FHttpRequestRef HttpRequest = HttpModule.Get().CreateRequest();
288 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOneSkyCreateProjectGroupWorker::Query_HttpRequestComplete)
289 Вызывает HttpRequest->SetURL(Url)
293 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("text/html; charset=utf-8"))
295 Вызывает HttpRequest->SetVerb(TEXT("POST"))
297 Вызывает HttpRequest->ProcessRequest()
299 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-151900"></a>

## FOneSkyCreateProjectGroupWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 302 · function

```
void FOneSkyCreateProjectGroupWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 302–317

```
304 Объявляет — bool bResult = false;
306 Если (bSucceeded)
308   Объявляет — UScriptStruct& StructType = *(FOneSkyCreateProjectGroupResponse::StaticStruct());
309   Записывает в bResult значение DeserializeResponseToStruct(&OutCreateProjectGroupResponse, StructType, HttpResponse)
312 Если (Command != nullptr)
314   Записывает в Command->bCommandSuccessful значение bResult
315   Вызывает FPlatformAtomics::InterlockedExchange(&(Command->bExecuteProcessed), 1)
```

<a id="sym-151901"></a>

## FOneSkyListProjectGroupLanguagesWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 324 · function

```
FName FOneSkyListProjectGroupLanguagesWorker::GetName() const
```

AST · строки 324–327

```
326 Возвращает "ListProjectGroupLanguagesWorker"
```

<a id="sym-151902"></a>

## FOneSkyListProjectGroupLanguagesWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 329 · function

```
bool FOneSkyListProjectGroupLanguagesWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

AST · строки 329–357

```
332 Записывает в Command значение &InCommand
334 Объявляет — TSharedPtr<FOneSkyListProjectGroupLanguagesOperation, ESPMode::ThreadSafe> ListProjectGroupLanguagesOp = StaticCastSharedRef<FOneSkyListProjectGroupLanguagesOperation>(InCommand.Operation);
336 Объявляет — int32 InProjectGroupId = -1;
338 Если (ListProjectGroupLanguagesOp.IsValid())
340   Записывает в InProjectGroupId значение ListProjectGroupLanguagesOp->GetInProjectGroupId()
343 Объявляет — FString Url = "https://platform.api.onesky.io/1/project-groups/" + FString::FromInt(InProjectGroupId) / "languages";
344 Записывает в Url значение AddAuthenticationParameters(InCommand.ConnectionInfo, Url)
346 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
347 Объявляет — FHttpRequestRef HttpRequest = HttpModule.Get().CreateRequest();
350 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOneSkyListProjectGroupLanguagesWorker::Query_HttpRequestComplete)
351 Вызывает HttpRequest->SetURL(Url)
352 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
353 Вызывает HttpRequest->SetVerb(TEXT("GET"))
354 Вызывает HttpRequest->ProcessRequest()
356 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-151903"></a>

## FOneSkyListProjectGroupLanguagesWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 359 · function

```
void FOneSkyListProjectGroupLanguagesWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 359–374

```
361 Объявляет — bool bResult = false;
363 Если (bSucceeded)
365   Объявляет — UScriptStruct& StructType = *(FOneSkyListProjectGroupLanguagesResponse::StaticStruct());
366   Записывает в bResult значение DeserializeResponseToStruct(&OutListProjectGroupLanguagesResponse, StructType, HttpResponse)
369 Если (Command != nullptr)
371   Записывает в Command->bCommandSuccessful значение bResult
372   Вызывает FPlatformAtomics::InterlockedExchange(&(Command->bExecuteProcessed), 1)
```

<a id="sym-151904"></a>

## FOneSkyListProjectsInGroupWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 382 · function

```
FName FOneSkyListProjectsInGroupWorker::GetName() const
```

AST · строки 382–385

```
384 Возвращает FName(TEXT("FOneSkyListProjectsInGroupWorker"))
```

<a id="sym-151905"></a>

## FOneSkyListProjectsInGroupWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 387 · function

```
bool FOneSkyListProjectsInGroupWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

AST · строки 387–414

```
390 Записывает в Command значение &InCommand
391 Объявляет — TSharedPtr<FOneSkyListProjectsInGroupOperation, ESPMode::ThreadSafe> ListProjectsInGroupOp = StaticCastSharedRef<FOneSkyListProjectsInGroupOperation>(InCommand.Operation);
393 Объявляет — int32 InProjectGroupId = -1;
395 Если (ListProjectsInGroupOp.IsValid())
397   Записывает в InProjectGroupId значение ListProjectsInGroupOp->GetInProjectGroupId()
400 Объявляет — FString Url = "https://platform.api.onesky.io/1/project-groups/" + FString::FromInt(InProjectGroupId) / "projects";
401 Записывает в Url значение AddAuthenticationParameters(InCommand.ConnectionInfo, Url)
403 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
404 Объявляет — FHttpRequestRef HttpRequest = HttpModule.Get().CreateRequest();
407 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOneSkyListProjectsInGroupWorker::Query_HttpRequestComplete)
408 Вызывает HttpRequest->SetURL(Url)
409 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
410 Вызывает HttpRequest->SetVerb(TEXT("GET"))
411 Вызывает HttpRequest->ProcessRequest()
413 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-151906"></a>

## FOneSkyListProjectsInGroupWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 416 · function

```
void FOneSkyListProjectsInGroupWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 416–431

```
418 Объявляет — bool bResult = false;
420 Если (bSucceeded)
422   Объявляет — UScriptStruct& StructType = *(FOneSkyListProjectsInGroupResponse::StaticStruct());
423   Записывает в bResult значение DeserializeResponseToStruct(&OutListProjectsInGroupResponse, StructType, HttpResponse)
426 Если (Command != nullptr)
428   Записывает в Command->bCommandSuccessful значение bResult
429   Вызывает FPlatformAtomics::InterlockedExchange(&(Command->bExecuteProcessed), 1)
```

<a id="sym-151907"></a>

## FOneSkyShowProjectWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 438 · function

```
FName FOneSkyShowProjectWorker::GetName() const
```

AST · строки 438–441

```
440 Возвращает FName(TEXT("FOneSkyShowProjectWorker"))
```

<a id="sym-151908"></a>

## FOneSkyShowProjectWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 443 · function

```
bool FOneSkyShowProjectWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

AST · строки 443–471

```
446 Записывает в Command значение &InCommand
448 Объявляет — TSharedPtr<FOneSkyShowProjectOperation, ESPMode::ThreadSafe> ShowProjectOp = StaticCastSharedRef<FOneSkyShowProjectOperation>(InCommand.Operation);
450 Объявляет — int32 InProjectId = -1;
452 Если (ShowProjectOp.IsValid())
454   Записывает в InProjectId значение ShowProjectOp->GetInProjectId()
457 Объявляет — FString Url = "https://platform.api.onesky.io/1/projects/" + FString::FromInt(InProjectId);
458 Записывает в Url значение AddAuthenticationParameters(InCommand.ConnectionInfo, Url)
460 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
461 Объявляет — FHttpRequestRef HttpRequest = HttpModule.Get().CreateRequest();
464 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOneSkyShowProjectWorker::Query_HttpRequestComplete)
465 Вызывает HttpRequest->SetURL(Url)
466 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
467 Вызывает HttpRequest->SetVerb(TEXT("GET"))
468 Вызывает HttpRequest->ProcessRequest()
470 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-151909"></a>

## FOneSkyShowProjectWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 473 · function

```
void FOneSkyShowProjectWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 473–488

```
475 Объявляет — bool bResult = false;
477 Если (bSucceeded)
479   Объявляет — UScriptStruct& StructType = *(FOneSkyShowProjectResponse::StaticStruct());
480   Записывает в bResult значение DeserializeResponseToStruct(&OutShowProjectResponse, StructType, HttpResponse)
483 Если (Command != nullptr)
485   Записывает в Command->bCommandSuccessful значение bResult
486   Вызывает FPlatformAtomics::InterlockedExchange(&(Command->bExecuteProcessed), 1)
```

<a id="sym-151910"></a>

## FOneSkyCreateProjectWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 495 · function

```
FName FOneSkyCreateProjectWorker::GetName() const
```

AST · строки 495–498

```
497 Возвращает FName(TEXT("FOneSkyCreateProjectWorker"))
```

<a id="sym-151911"></a>

## FOneSkyCreateProjectWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 500 · function

```
bool FOneSkyCreateProjectWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

AST · строки 500–536

```
503 Записывает в Command значение &InCommand
505 Объявляет — TSharedPtr<FOneSkyCreateProjectOperation, ESPMode::ThreadSafe> CreateProjectOp = StaticCastSharedRef<FOneSkyCreateProjectOperation>(InCommand.Operation);
507 Объявляет — FString InProjectGroupName = "";
508 Объявляет — FString InProjectDescription = "";
509 Объявляет — FString InProjectType = "";
510 Объявляет — int32 InProjectGroupId = -1;
512 Если (CreateProjectOp.IsValid())
515   Записывает в InProjectGroupName значение FPlatformHttp::UrlEncode(CreateProjectOp->GetInProjectGroupName())
516   Записывает в InProjectDescription значение FPlatformHttp::UrlEncode(CreateProjectOp->GetInProjectDescription())
517   Записывает в InProjectType значение FPlatformHttp::UrlEncode(CreateProjectOp->GetInProjectType())
518   Записывает в InProjectGroupId значение CreateProjectOp->GetInProjectGroupId()
521 Объявляет — FString Url = "https://platform.api.onesky.io/1/project-groups/" + FString::FromInt(InProjectGroupId) + "/projects";
522 Объявляет — FString Parameters = GetAuthenticationParameters(InCommand.ConnectionInfo) + FString(TEXT("&name=")) + InProjectGroupName + FString(TEXT("&description=")) + InProjectDescription + FString(TEXT("&project_type=") + InProjectType);
523 Обновляет Url операцией += с "?" + Parameters
525 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
526 Объявляет — FHttpRequestRef HttpRequest = HttpModule.Get().CreateRequest();
529 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOneSkyCreateProjectWorker::Query_HttpRequestComplete)
530 Вызывает HttpRequest->SetURL(Url)
531 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("text/html; charset=utf-8"))
532 Вызывает HttpRequest->SetVerb(TEXT("POST"))
533 Вызывает HttpRequest->ProcessRequest()
535 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-151912"></a>

## FOneSkyCreateProjectWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 538 · function

```
void FOneSkyCreateProjectWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 538–553

```
540 Объявляет — bool bResult = false;
542 Если (bSucceeded)
544   Объявляет — UScriptStruct& StructType = *(FOneSkyCreateProjectResponse::StaticStruct());
545   Записывает в bResult значение DeserializeResponseToStruct(&OutCreateProjectResponse, StructType, HttpResponse)
548 Если (Command != nullptr)
550   Записывает в Command->bCommandSuccessful значение bResult
551   Вызывает FPlatformAtomics::InterlockedExchange(&(Command->bExecuteProcessed), 1)
```

<a id="sym-151913"></a>

## FOneSkyListProjectLanguagesWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 560 · function

```
FName FOneSkyListProjectLanguagesWorker::GetName() const
```

AST · строки 560–563

```
562 Возвращает "ListProjectLanguagesWorker"
```

<a id="sym-151914"></a>

## FOneSkyListProjectLanguagesWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 565 · function

```
bool FOneSkyListProjectLanguagesWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

AST · строки 565–593

```
568 Записывает в Command значение &InCommand
570 Объявляет — TSharedPtr<FOneSkyListProjectLanguagesOperation, ESPMode::ThreadSafe> ListProjectLanguagesOp = StaticCastSharedRef<FOneSkyListProjectLanguagesOperation>(InCommand.Operation);
572 Объявляет — int32 InProjectId = -1;
574 Если (ListProjectLanguagesOp.IsValid())
576   Записывает в InProjectId значение ListProjectLanguagesOp->GetInProjectId()
579 Объявляет — FString Url = "https://platform.api.onesky.io/1/projects/" + FString::FromInt(InProjectId) / "languages";
580 Записывает в Url значение AddAuthenticationParameters(InCommand.ConnectionInfo, Url)
582 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
583 Объявляет — FHttpRequestRef HttpRequest = HttpModule.Get().CreateRequest();
586 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOneSkyListProjectLanguagesWorker::Query_HttpRequestComplete)
587 Вызывает HttpRequest->SetURL(Url)
588 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
589 Вызывает HttpRequest->SetVerb(TEXT("GET"))
590 Вызывает HttpRequest->ProcessRequest()
592 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-151915"></a>

## FOneSkyListProjectLanguagesWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 595 · function

```
void FOneSkyListProjectLanguagesWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 595–610

```
597 Объявляет — bool bResult = false;
599 Если (bSucceeded)
601   Объявляет — UScriptStruct& StructType = *(FOneSkyListProjectLanguagesResponse::StaticStruct());
602   Записывает в bResult значение DeserializeResponseToStruct(&OutListProjectLanguagesResponse, StructType, HttpResponse)
605 Если (Command != nullptr)
607   Записывает в Command->bCommandSuccessful значение bResult
608   Вызывает FPlatformAtomics::InterlockedExchange(&(Command->bExecuteProcessed), 1)
```

<a id="sym-151916"></a>

## FOneSkyTranslationStatusWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 617 · function

```
FName FOneSkyTranslationStatusWorker::GetName() const
```

AST · строки 617–620

```
619 Возвращает "TranslationStatusWorker"
```

<a id="sym-151917"></a>

## FOneSkyTranslationStatusWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 622 · function

```
bool FOneSkyTranslationStatusWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

AST · строки 622–653

```
625 Записывает в Command значение &InCommand
626 Объявляет — TSharedPtr<FOneSkyTranslationStatusOperation, ESPMode::ThreadSafe> TranslationStatusOp = StaticCastSharedRef<FOneSkyTranslationStatusOperation>(InCommand.Operation);
628 Объявляет — int32 InProjectId = -1;
629 Объявляет — FString InFileName = "";
630 Объявляет — FString InLocale = "";
632 Если (TranslationStatusOp.IsValid())
634   Записывает в InProjectId значение TranslationStatusOp->GetInProjectId()
635   Записывает в InFileName значение FPlatformHttp::UrlEncode(TranslationStatusOp->GetInFileName())
636   Записывает в InLocale значение FPlatformHttp::UrlEncode(TranslationStatusOp->GetInLocale())
639 Объявляет — FString Url = AddAuthenticationParameters(InCommand.ConnectionInfo, "https://platform.api.onesky.io/1/projects/" + FString::FromInt(InProjectId) / "translations/status");
640 Обновляет Url операцией += с FString(TEXT("&file_name=")) + InFileName + FString(TEXT("&locale=")) + InLocale
642 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
643 Объявляет — FHttpRequestRef HttpRequest = HttpModule.Get().CreateRequest();
646 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOneSkyTranslationStatusWorker::Query_HttpRequestComplete)
647 Вызывает HttpRequest->SetURL(Url)
648 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
649 Вызывает HttpRequest->SetVerb(TEXT("GET"))
650 Вызывает HttpRequest->ProcessRequest()
652 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-151918"></a>

## FOneSkyTranslationStatusWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 655 · function

```
void FOneSkyTranslationStatusWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 655–670

```
657 Объявляет — bool bResult = false;
659 Если (bSucceeded)
661   Объявляет — UScriptStruct& StructType = *(FOneSkyTranslationStatusResponse::StaticStruct());
662   Записывает в bResult значение DeserializeResponseToStruct(&OutTranslationStatusResponse, StructType, HttpResponse)
665 Если (Command != nullptr)
667   Записывает в Command->bCommandSuccessful значение bResult
668   Вызывает FPlatformAtomics::InterlockedExchange(&(Command->bExecuteProcessed), 1)
```

<a id="sym-151919"></a>

## FOneSkyTranslationExportWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 677 · function

```
FName FOneSkyTranslationExportWorker::GetName() const
```

AST · строки 677–680

```
679 Возвращает "TranslationExportWorker"
```

<a id="sym-151920"></a>

## FOneSkyTranslationExportWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 682 · function

```
bool FOneSkyTranslationExportWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

AST · строки 682–731

```
685 Записывает в Command значение &InCommand
686 Объявляет — TSharedPtr<FDownloadLocalizationTargetFile, ESPMode::ThreadSafe> DownloadLocTargetOp = StaticCastSharedRef<FDownloadLocalizationTargetFile>(InCommand.Operation);
688 Объявляет — FGuid InTargetGuid;
689 Объявляет — FString InLocale;
690 Объявляет — FString InRelativeOutputFilePathAndName;
692 Если (DownloadLocTargetOp.IsValid())
694   Записывает в InTargetGuid значение DownloadLocTargetOp->GetInTargetGuid()
695   Записывает в InLocale значение FPlatformHttp::UrlEncode(DownloadLocTargetOp->GetInLocale())
696   Записывает в InRelativeOutputFilePathAndName значение DownloadLocTargetOp->GetInRelativeOutputFilePathAndName()
699 Объявляет — int32 InProjectId = -1;
700 Объявляет — FString InSourceFileName = "";
701 Объявляет — FString InExportFileName = "";
704 Объявляет — FOneSkyLocalizationTargetSetting* Settings = FOneSkyLocalizationServiceModule::Get().AccessSettings().GetSettingsForTarget(InTargetGuid);
705 Если (Settings != nullptr)
707   Объявляет — ILocalizationServiceProvider& Provider = ILocalizationServiceModule::Get().GetProvider();
708   Записывает в InProjectId значение Settings->OneSkyProjectId
709   Записывает в InSourceFileName значение FPlatformHttp::UrlEncode(Settings->OneSkyFileName)
710   Записывает в InExportFileName значение FPlatformHttp::UrlEncode(FPaths::ConvertRelativePathToFull(InRelativeOutputFilePathAndName))
713 Объявляет — FString Url = AddAuthenticationParameters(InCommand.ConnectionInfo, "https://platform.api.onesky.io/1/projects/" + FString::FromInt(InProjectId) / "translations");
714 Обновляет Url операцией += с FString(TEXT("&source_file_name=")) + InSourceFileName + FString(TEXT("&locale=")) + InLocale
715 Если (!InExportFileName.IsEmpty())
717   Обновляет Url операцией += с "&export_file_name=" + InExportFileName
720 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
721 Объявляет — FHttpRequestRef HttpRequest = HttpModule.Get().CreateRequest();
724 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOneSkyTranslationExportWorker::Query_HttpRequestComplete)
725 Вызывает HttpRequest->SetURL(Url)
726 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
727 Вызывает HttpRequest->SetVerb(TEXT("GET"))
728 Вызывает HttpRequest->ProcessRequest()
730 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-151921"></a>

## FOneSkyTranslationExportWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 733 · function

```
void FOneSkyTranslationExportWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 733–844

```
735 Объявляет — bool bResult = false;
737 Если (bSucceeded)
739   Объявляет — FString ResponseStr = HttpResponse->GetContentAsString();
740   Объявляет — FText ErrorText;
742   Если (HttpResponse.IsValid())
744     Объявляет — EHttpResponseCodes::Type ResponseCode = (EHttpResponseCodes::Type) HttpResponse->GetResponseCode();
746     Если (EHttpResponseCodes::IsOk(ResponseCode))
749       Если (ResponseCode == EHttpResponseCodes::Accepted)
751         Если (Command != nullptr)
753           Объявляет — TSharedPtr<FDownloadLocalizationTargetFile, ESPMode::ThreadSafe> TranslationExportOp = StaticCastSharedRef<FDownloadLocalizationTargetFile>(Command->Operation);
754           Если (TranslationExportOp.IsValid())
757             Объявляет — TSharedRef<FDownloadLocalizationTargetFile, ESPMode::ThreadSafe> NewTranslationExportLanguagesOp = ILocalizationServiceOperation::Create<FDownloadLocalizationTargetFile>();
758             Вызывает NewTranslationExportLanguagesOp->SetInTargetGuid(TranslationExportOp->GetInTargetGuid())
759             Вызывает NewTranslationExportLanguagesOp->SetInLocale(TranslationExportOp->GetInLocale())
760             Вызывает NewTranslationExportLanguagesOp->SetInRelativeOutputFilePathAndName(TranslationExportOp->GetInRelativeOutputFilePathAndName())
765             Записывает в ErrorText значение LOCTEXT("TranslationExportQueryFailedRetryNotImplemented", "Translation Export Query Failed: Retry not yet implemented.")
766             Записывает в bResult значение false
768           Иначе
770             Записывает в ErrorText значение LOCTEXT("TranslationExportQueryFailedTranslationExportOpInvalid", "Translation Export Query Failed: Translation Export Operation is invalid.")
773           Завершает вызов без значения
775         Иначе
777           Записывает в ErrorText значение LOCTEXT("TranslationExportQueryFailedCommandNull", "Translation Export Query Failed: Command is null.")
780       Иначе
780         Если (ResponseCode == EHttpResponseCodes::NoContent)
782           Записывает в bResult значение false
785         Иначе
787           Если (Command != nullptr)
789             Объявляет — TSharedPtr<FDownloadLocalizationTargetFile, ESPMode::ThreadSafe> TranslationExportOp = StaticCastSharedRef<FDownloadLocalizationTargetFile>(Command->Operation);
790             Если (TranslationExportOp.IsValid())
793               Объявляет — FString Filename = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / TranslationExportOp->GetInRelativeOutputFilePathAndName());
795               Если (Filename.IsEmpty())
797                 Записывает в ErrorText значение LOCTEXT("InvalidExportFilename", "Export filename is invalid")
798                 Записывает в bResult значение false
800               Иначе
800                 Если (FFileHelper::SaveStringToFile(ResponseStr, *Filename, FFileHelper::EEncodingOptions::ForceUnicode))
802                   Записывает в bResult значение true
804                 Иначе
806                   Записывает в ErrorText значение LOCTEXT("FailedToWriteFile", "Could not write file.")
807                   Записывает в bResult значение false
810             Иначе
812               Записывает в ErrorText значение LOCTEXT("ExportFilenameNotFound", "Could not find export file name.")
813               Записывает в bResult значение false
818     Иначе
820       Записывает в ErrorText значение FText::Format(LOCTEXT("InvalidResponse", "Invalid response. code={0} error={1}"), FText::FromString(FString::FromInt(HttpResponse->GetResponseCode())), FText::FromString(ResponseStr))
824   Если (!bResult)
826     Вызывает UE_LOGF(LogLocalizationService, Warning, "%ls", *(ErrorText.ToString()))
827     Если (Command != nullptr)
829       Вызывает Command->ErrorMessages.Add(ErrorText)
830       Объявляет — TSharedPtr<FDownloadLocalizationTargetFile, ESPMode::ThreadSafe> DownloadLocTargetOp = StaticCastSharedRef<FDownloadLocalizationTargetFile>(Command->Operation);
831       Если (DownloadLocTargetOp.IsValid())
833         Вызывает DownloadLocTargetOp->SetOutErrorText(ErrorText)
839 Если (Command != nullptr)
841   Записывает в Command->bCommandSuccessful значение bResult
842   Вызывает FPlatformAtomics::InterlockedExchange(&(Command->bExecuteProcessed), 1)
```

<a id="sym-151922"></a>

## FOneSkyListUploadedFilesWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 851 · function

```
FName FOneSkyListUploadedFilesWorker::GetName() const
```

AST · строки 851–854

```
853 Возвращает "ListUploadedFilesWorker"
```

<a id="sym-151923"></a>

## FOneSkyListUploadedFilesWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 856 · function

```
bool FOneSkyListUploadedFilesWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

AST · строки 856–890

```
859 Записывает в Command значение &InCommand
860 Объявляет — TSharedPtr<FOneSkyListUploadedFilesOperation, ESPMode::ThreadSafe> ListUploadedFilesOp = StaticCastSharedRef<FOneSkyListUploadedFilesOperation>(InCommand.Operation);
862 Объявляет — int32 InProjectId = -1;
863 Объявляет — int32 InStartPage = -1;
864 Объявляет — int32 InItemsPerPage = -1;
866 Если (ListUploadedFilesOp.IsValid())
868   Записывает в InProjectId значение ListUploadedFilesOp->GetInProjectId()
869   Записывает в InStartPage значение ListUploadedFilesOp->GetInStartPage()
870   Записывает в InItemsPerPage значение ListUploadedFilesOp->GetInItemsPerPage()
873 Объявляет — FString Url = AddAuthenticationParameters(InCommand.ConnectionInfo, "https://platform.api.onesky.io/1/projects/" + FString::FromInt(InProjectId) / "files");
874 Если (InStartPage != -1 && InItemsPerPage != -1)
876   Обновляет Url операцией += с FString(TEXT("&page=")) + FString::FromInt(InStartPage) + FString(TEXT("&per_page=")) + FString::FromInt(InItemsPerPage)
879 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
880 Объявляет — FHttpRequestRef HttpRequest = HttpModule.Get().CreateRequest();
883 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOneSkyListUploadedFilesWorker::Query_HttpRequestComplete)
884 Вызывает HttpRequest->SetURL(Url)
885 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
886 Вызывает HttpRequest->SetVerb(TEXT("GET"))
887 Вызывает HttpRequest->ProcessRequest()
889 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-151924"></a>

## FOneSkyListUploadedFilesWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 892 · function

```
void FOneSkyListUploadedFilesWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 892–907

```
894 Объявляет — bool bResult = false;
896 Если (bSucceeded)
898   Объявляет — UScriptStruct& StructType = *(FOneSkyListUploadedFilesResponse::StaticStruct());
899   Записывает в bResult значение DeserializeResponseToStruct(&OutListUploadedFilesResponse, StructType, HttpResponse)
902 Если (Command != nullptr)
904   Записывает в Command->bCommandSuccessful значение bResult
905   Вызывает FPlatformAtomics::InterlockedExchange(&(Command->bExecuteProcessed), 1)
```

<a id="sym-151925"></a>

## FOneSkyUploadFileWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 914 · function

```
FName FOneSkyUploadFileWorker::GetName() const
```

AST · строки 914–917

```
916 Возвращает "UploadFileWorker"
```

<a id="sym-151926"></a>

## FOneSkyUploadFileWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 919 · function

```
bool FOneSkyUploadFileWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

AST · строки 919–988

```
922 Записывает в Command значение &InCommand
923 Объявляет — TSharedPtr<FUploadLocalizationTargetFile, ESPMode::ThreadSafe> UploadFileOp = StaticCastSharedRef<FUploadLocalizationTargetFile>(InCommand.Operation);
925 Объявляет — FGuid InTargetGuid;
926 Объявляет — FString InFilePathAndName = "";
927 Объявляет — FString InLocale = "";
928 Объявляет — bool bInIsKeepingAllStrings = true;
929 Объявляет — FString InFileFormat = "";
931 Если (UploadFileOp.IsValid())
933   Записывает в InTargetGuid значение UploadFileOp->GetInTargetGuid()
934   Записывает в InLocale значение UploadFileOp->GetInLocale()
936   Записывает в InFilePathAndName значение FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / UploadFileOp->GetInRelativeInputFilePathAndName())
937   Записывает в bInIsKeepingAllStrings значение UploadFileOp->GetPreserveAllText()
938   Записывает в InFileFormat значение GetFileFormat(FPaths::GetExtension(InFilePathAndName, true))
941 Объявляет — int32 InProjectId = -1;
942 Объявляет — FString InOneSkyTargetFileName = "";
945 Объявляет — FOneSkyLocalizationTargetSetting* Settings = FOneSkyLocalizationServiceModule::Get().AccessSettings().GetSettingsForTarget(InTargetGuid);
946 Если (Settings != nullptr)
948   Записывает в InProjectId значение Settings->OneSkyProjectId
949   Записывает в InOneSkyTargetFileName значение FPlatformHttp::UrlEncode(Settings->OneSkyFileName)
952 Объявляет — FString Url = AddAuthenticationParameters(InCommand.ConnectionInfo, "https://platform.api.onesky.io/1/projects/" + FString::FromInt(InProjectId) / "files");
953 Обновляет Url операцией += с "&file_format=" + InFileFormat + "&locale=" + InLocale
954 Если (!bInIsKeepingAllStrings)
956   Обновляет Url операцией += с "&is_keeping_all_strings=false"
959 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
960 Объявляет — FHttpRequestRef HttpRequest = HttpModule.Get().CreateRequest();
963 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOneSkyUploadFileWorker::Query_HttpRequestComplete)
964 Вызывает HttpRequest->SetURL(Url)
965 Объявляет — FString Boundary = "---------------------------" + FString::FromInt(FDateTime::Now().GetTicks());
966 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("multipart/form-data; boundary =" + Boundary))
967 Вызывает HttpRequest->SetVerb(TEXT("POST"))
969 Объявляет — FString FileContents;
970 Если (FFileHelper::LoadFileToString(FileContents, *InFilePathAndName))
973   Объявляет — FString PrefixBoundry = "\r\n--" + Boundary + "\r\n";
974   Объявляет — FString FileHeader = "Content-Disposition: form-data; name=\"file\"; filename=\"" + InOneSkyTargetFileName + "\"\r\nContent-Type: " + InFileFormat + "\r\n\r\n";
975   Объявляет — FString SuffixBoundary = "\r\n--" + Boundary + "--\r\n";
976   Объявляет — FString ContentsString = PrefixBoundry + FileHeader + FileContents + SuffixBoundary;
978   Вызывает HttpRequest->SetContentAsString(ContentsString)
979   Вызывает HttpRequest->ProcessRequest()
981 Иначе
983   Записывает в Command->bCommandSuccessful значение false
984   Вызывает FPlatformAtomics::InterlockedExchange(&(Command->bExecuteProcessed), 1)
987 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-151927"></a>

## FOneSkyUploadFileWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 990 · function

```
void FOneSkyUploadFileWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 990–1033

```
992 Объявляет — bool bResult = false;
994 Если (bSucceeded)
996   Объявляет — UScriptStruct& StructType = *(FOneSkyUploadFileResponse::StaticStruct());
997   Записывает в bResult значение DeserializeResponseToStruct(&OutUploadFileResponse, StructType, HttpResponse)
1000 Если (bResult)
1002   Объявляет — TSharedPtr<FUploadLocalizationTargetFile, ESPMode::ThreadSafe> UploadFileOp = StaticCastSharedRef<FUploadLocalizationTargetFile>(Command->Operation);
1004   Объявляет — FGuid InTargetGuid;
1005   Объявляет — int32 InProjectId = -1;
1007   Если (UploadFileOp.IsValid())
1009     Записывает в InTargetGuid значение UploadFileOp->GetInTargetGuid()
1012     Объявляет — FOneSkyLocalizationTargetSetting* Settings = FOneSkyLocalizationServiceModule::Get().AccessSettings().GetSettingsForTarget(InTargetGuid);
1013     Если (Settings != nullptr)
1015       Записывает в InProjectId значение Settings->OneSkyProjectId
1019   Объявляет — FShowImportTaskQueueItem ImportTaskQueueItem;
1020   Записывает в ImportTaskQueueItem.ImportId значение OutUploadFileResponse.data.import.id
1021   Записывает в ImportTaskQueueItem.ProjectId значение InProjectId
1023   Записывает в ImportTaskQueueItem.ExecutionDelayInSeconds значение 60.0f
1024   Записывает в ImportTaskQueueItem.CreatedTimestamp значение FDateTime::UtcNow()
1025   Вызывает FOneSkyLocalizationServiceModule::Get().GetProvider().EnqueShowImportTask(ImportTaskQueueItem)
1028 Если (Command != nullptr)
1030   Записывает в Command->bCommandSuccessful значение bResult
1031   Вызывает FPlatformAtomics::InterlockedExchange(&(Command->bExecuteProcessed), 1)
```

<a id="sym-151928"></a>

## FOneSkyListPhraseCollectionsWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 1040 · function

```
FName FOneSkyListPhraseCollectionsWorker::GetName() const
```

AST · строки 1040–1043

```
1042 Возвращает "ListPhraseCollections"
```

<a id="sym-151929"></a>

## FOneSkyListPhraseCollectionsWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 1045 · function

```
bool FOneSkyListPhraseCollectionsWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

AST · строки 1045–1083

```
1048 Записывает в Command значение &InCommand
1049 Объявляет — TSharedPtr<FOneSkyListPhraseCollectionsOperation, ESPMode::ThreadSafe> ListPhraseCollectionsOp = StaticCastSharedRef<FOneSkyListPhraseCollectionsOperation>(InCommand.Operation);
1051 Объявляет — int32 InProjectId = -1;
1052 Объявляет — int32 InPage = -1;
1053 Объявляет — int32 InItemsPerPage = -1;
1055 Если (ListPhraseCollectionsOp.IsValid())
1057   Записывает в InProjectId значение ListPhraseCollectionsOp->GetInProjectId()
1058   Записывает в InPage значение ListPhraseCollectionsOp->GetInPage()
1059   Записывает в InItemsPerPage значение ListPhraseCollectionsOp->GetInItemsPerPage()
1062 Объявляет — FString Url = AddAuthenticationParameters(InCommand.ConnectionInfo, "https://platform.api.onesky.io/1/projects/" + FString::FromInt(InProjectId) / "phrase-collections");
1063 Если (InPage >= 1)
1065   Обновляет Url операцией += с FString(TEXT("&page=")) + FString::FromInt(InPage)
1067 Если (InItemsPerPage >= 1)
1069   Обновляет Url операцией += с FString(TEXT("&per_page=")) + FString::FromInt(InItemsPerPage)
1072 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
1073 Объявляет — FHttpRequestRef HttpRequest = HttpModule.Get().CreateRequest();
1076 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOneSkyListPhraseCollectionsWorker::Query_HttpRequestComplete)
1077 Вызывает HttpRequest->SetURL(Url)
1078 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
1079 Вызывает HttpRequest->SetVerb(TEXT("GET"))
1080 Вызывает HttpRequest->ProcessRequest()
1082 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-151930"></a>

## FOneSkyListPhraseCollectionsWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 1085 · function

```
void FOneSkyListPhraseCollectionsWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 1085–1100

```
1087 Объявляет — bool bResult = false;
1089 Если (bSucceeded)
1091   Объявляет — UScriptStruct& StructType = *(FOneSkyListPhraseCollectionsResponse::StaticStruct());
1092   Записывает в bResult значение DeserializeResponseToStruct(&OutListPhraseCollectionsResponse, StructType, HttpResponse)
1095 Если (Command != nullptr)
1097   Записывает в Command->bCommandSuccessful значение bResult
1098   Вызывает FPlatformAtomics::InterlockedExchange(&(Command->bExecuteProcessed), 1)
```

<a id="sym-151931"></a>

## FOneSkyShowImportTaskWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 1107 · function

```
FName FOneSkyShowImportTaskWorker::GetName() const
```

AST · строки 1107–1110

```
1109 Возвращает "ShowImportTask"
```

<a id="sym-151932"></a>

## FOneSkyShowImportTaskWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 1112 · function

```
bool FOneSkyShowImportTaskWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

AST · строки 1112–1154

```
1115 Записывает в Command значение &InCommand
1117 Объявляет — TSharedPtr<FOneSkyShowImportTaskOperation, ESPMode::ThreadSafe> ShowImportTaskOp = StaticCastSharedRef<FOneSkyShowImportTaskOperation>(InCommand.Operation);
1119 Объявляет — int32 InProjectId = -1;
1120 Объявляет — int32 InImportId = -1;
1121 Объявляет — int32 InExecutionDelayInSeconds = -1;
1122 Объявляет — FDateTime InCreationTimeStamp = FDateTime(1970, 1, 1);
1124 Если (ShowImportTaskOp.IsValid())
1126   Записывает в InProjectId значение ShowImportTaskOp->GetInProjectId()
1127   Записывает в InImportId значение ShowImportTaskOp->GetInImportId()
1128   Записывает в InExecutionDelayInSeconds значение ShowImportTaskOp->GetInExecutionDelayInSeconds()
1129   Записывает в InCreationTimeStamp значение ShowImportTaskOp->GetInCreationTimestamp()
1132 Объявляет — double ElapsedTimeInSeconds = (FDateTime::UtcNow() - InCreationTimeStamp).GetTotalSeconds();
1134 Цикл с условием — while (!IsEngineExitRequested() && (ElapsedTimeInSeconds <= InExecutionDelayInSeconds))
1136   Записывает в ElapsedTimeInSeconds значение (FDateTime::UtcNow() - InCreationTimeStamp).GetTotalSeconds()
1137   Вызывает FPlatformProcess::Sleep(0.05f)
1140 Объявляет — FString Url = "https://platform.api.onesky.io/1/projects/" + FString::FromInt(InProjectId) / "import-tasks/" + FString::FromInt(InImportId);
1141 Записывает в Url значение AddAuthenticationParameters(InCommand.ConnectionInfo, Url)
1143 Объявляет — FHttpModule& HttpModule = FModuleManager::LoadModuleChecked<FHttpModule>("HTTP");
1144 Объявляет — FHttpRequestRef HttpRequest = HttpModule.Get().CreateRequest();
1147 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOneSkyShowImportTaskWorker::Query_HttpRequestComplete)
1148 Вызывает HttpRequest->SetURL(Url)
1149 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json; charset=utf-8"))
1150 Вызывает HttpRequest->SetVerb(TEXT("GET"))
1151 Вызывает HttpRequest->ProcessRequest()
1153 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-151933"></a>

## FOneSkyShowImportTaskWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.cpp, строка 1156 · function

```
void FOneSkyShowImportTaskWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 1156–1206

```
1158 Объявляет — bool bResult = false;
1160 Если (bSucceeded)
1162   Объявляет — UScriptStruct& StructType = *(FOneSkyShowImportTaskResponse::StaticStruct());
1163   Записывает в bResult значение DeserializeResponseToStruct(&OutShowImportTaskResponse, StructType, HttpResponse)
1166 Если (bResult)
1168   Объявляет — TSharedPtr<FOneSkyShowImportTaskOperation, ESPMode::ThreadSafe> ShowImportTaskOp = StaticCastSharedRef<FOneSkyShowImportTaskOperation>(Command->Operation);
1170   Объявляет — int32 InProjectId = -1;
1171   Объявляет — int32 InImportId = -1;
1172   Объявляет — int32 InExecutionDelayInSeconds = -1;
1174   Если (ShowImportTaskOp.IsValid())
1176     Записывает в InProjectId значение ShowImportTaskOp->GetInProjectId()
1177     Записывает в InImportId значение ShowImportTaskOp->GetInImportId()
1178     Записывает в InExecutionDelayInSeconds значение ShowImportTaskOp->GetInExecutionDelayInSeconds()
1180     Если (OutShowImportTaskResponse.data.status == "in-progress")
1182       Объявляет — FShowImportTaskQueueItem ImportTaskQueueItem;
1183       Записывает в ImportTaskQueueItem.ImportId значение InImportId
1184       Записывает в ImportTaskQueueItem.ProjectId значение InProjectId
1185       Записывает в ImportTaskQueueItem.ExecutionDelayInSeconds значение InExecutionDelayInSeconds
1186       Записывает в ImportTaskQueueItem.CreatedTimestamp значение FDateTime::UtcNow()
1187       Вызывает FOneSkyLocalizationServiceModule::Get().GetProvider().EnqueShowImportTask(ImportTaskQueueItem)
1189     Иначе
1189       Если (OutShowImportTaskResponse.data.status == "failed")
1191         Объявляет — FString CultureName = OutShowImportTaskResponse.data.file.locale.code;
1192         Объявляет — FString TargetName = OutShowImportTaskResponse.data.file.name;
1193         Объявляет — FText FailureText = FText::Format(LOCTEXT("ImportTaskFailed", "{0} translations for {1} target failed to import to OneSky!"), FText::FromString(CultureName), FText::FromString(TargetName));
1194         Объявляет — FMessageLog LocalizationServiceMessageLog("TranslationEditor");
1195         Вызывает LocalizationServiceMessageLog.Error(FailureText)
1196         Вызывает LocalizationServiceMessageLog.Notify(FailureText, EMessageSeverity::Error, true)
1201 Если (Command != nullptr)
1203   Записывает в Command->bCommandSuccessful значение bResult
1204   Вызывает FPlatformAtomics::InterlockedExchange(&(Command->bExecuteProcessed), 1)
```

<a id="sym-151934"></a>

## FOneSkyConnect::~FOneSkyConnect

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 22 · function

```
FOneSkyConnect::~FOneSkyConnect()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-151935"></a>

## FOneSkyConnect::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 24 · prototype

```
FName FOneSkyConnect::GetName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151890)

Комментарий исходника

```
IOneSkyLocalizationServiceWorker interface
```

<a id="sym-151936"></a>

## FOneSkyConnect::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 25 · prototype

```
bool FOneSkyConnect::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151891)

<a id="sym-151937"></a>

## FOneSkyConnect::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 26 · function

```
bool FOneSkyConnect::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-151938"></a>

## FOneSkyListProjectGroupsOperation::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 41 · function

```
FName FOneSkyListProjectGroupsOperation::GetName() const
```

AST · строки 41–44

```
43 Возвращает "ListProjectGroups"
```

<a id="sym-151939"></a>

## FOneSkyListProjectGroupsOperation::GetInProgressString

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 46 · function

```
FText FOneSkyListProjectGroupsOperation::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "OneSkyLocalizationService_ListProjectGroupsWorker", "Listing Project Groups in OneSky...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает LOCTEXT("OneSkyLocalizationService_ListProjectGroupsWorker", "Listing Project Groups in OneSky...")
```

<a id="sym-151940"></a>

## FOneSkyListProjectGroupsOperation::FOneSkyListProjectGroupsOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 51 · function

```
FOneSkyListProjectGroupsOperation::FOneSkyListProjectGroupsOperation()
```

AST · строки 51–51

```
51 Инициализирует — : InStartPage(-1), InItemsPerPage(-1)
51 Пустое тело функции.
```

<a id="sym-151941"></a>

## FOneSkyListProjectGroupsOperation::SetInStartPage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 53 · function

```
void FOneSkyListProjectGroupsOperation::SetInStartPage(int32 NewStartPage)
```

Выполняет присваивание InStartPage из NewStartPage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в InStartPage значение NewStartPage
```

<a id="sym-151942"></a>

## FOneSkyListProjectGroupsOperation::GetInStartPage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 58 · function

```
int32 FOneSkyListProjectGroupsOperation::GetInStartPage()
```

AST · строки 58–61

```
60 Возвращает InStartPage
```

<a id="sym-151943"></a>

## FOneSkyListProjectGroupsOperation::SetInItemsPerPage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 63 · function

```
void FOneSkyListProjectGroupsOperation::SetInItemsPerPage(int32 NewItemsPerPage)
```

Выполняет присваивание InItemsPerPage из NewItemsPerPage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в InItemsPerPage значение NewItemsPerPage
```

<a id="sym-151944"></a>

## FOneSkyListProjectGroupsOperation::GetInItemsPerPage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 68 · function

```
int32 FOneSkyListProjectGroupsOperation::GetInItemsPerPage()
```

AST · строки 68–71

```
70 Возвращает InItemsPerPage
```

<a id="sym-151945"></a>

## FOneSkyListProjectGroupsWorker::~FOneSkyListProjectGroupsWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 82 · function

```
FOneSkyListProjectGroupsWorker::~FOneSkyListProjectGroupsWorker()
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-151946"></a>

## FOneSkyListProjectGroupsWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 84 · prototype

```
FName FOneSkyListProjectGroupsWorker::GetName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151894)

Комментарий исходника

```
IOneSkyLocalizationServiceWorker interface
```

<a id="sym-151947"></a>

## FOneSkyListProjectGroupsWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 85 · prototype

```
bool FOneSkyListProjectGroupsWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151892)

<a id="sym-151948"></a>

## FOneSkyListProjectGroupsWorker::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 86 · function

```
bool FOneSkyListProjectGroupsWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-151949"></a>

## FOneSkyListProjectGroupsWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 87 · prototype

```
void FOneSkyListProjectGroupsWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-0152.md#sym-151893)

<a id="sym-151950"></a>

## FOneSkyShowProjectGroupOperation::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 109 · function

```
FName FOneSkyShowProjectGroupOperation::GetName() const
```

AST · строки 109–112

```
111 Возвращает "ShowProjectGroup"
```

<a id="sym-151951"></a>

## FOneSkyShowProjectGroupOperation::GetInProgressString

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 114 · function

```
FText FOneSkyShowProjectGroupOperation::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "OneSkyLocalizationService_ShowProjectGroupWorker", "Showing Project Group in OneSky...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает LOCTEXT("OneSkyLocalizationService_ShowProjectGroupWorker", "Showing Project Group in OneSky...")
```

<a id="sym-151952"></a>

## FOneSkyShowProjectGroupOperation::FOneSkyShowProjectGroupOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 119 · function

```
FOneSkyShowProjectGroupOperation::FOneSkyShowProjectGroupOperation()
```

AST · строки 119–119

```
119 Инициализирует — : InProjectGroupId(-1)
119 Пустое тело функции.
```

<a id="sym-151953"></a>

## FOneSkyShowProjectGroupOperation::GetInProjectGroupId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 121 · function

```
int32 FOneSkyShowProjectGroupOperation::GetInProjectGroupId()
```

AST · строки 121–124

```
123 Возвращает InProjectGroupId
```

<a id="sym-151954"></a>

## FOneSkyShowProjectGroupOperation::SetInProjectGroupId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 126 · function

```
void FOneSkyShowProjectGroupOperation::SetInProjectGroupId(int32 NewProjectGroupId)
```

Выполняет присваивание InProjectGroupId из NewProjectGroupId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–129

```
128 Записывает в InProjectGroupId значение NewProjectGroupId
```

<a id="sym-151955"></a>

## FOneSkyShowProjectGroupWorker::~FOneSkyShowProjectGroupWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 139 · function

```
FOneSkyShowProjectGroupWorker::~FOneSkyShowProjectGroupWorker()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-151956"></a>

## FOneSkyShowProjectGroupWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 141 · prototype

```
FName FOneSkyShowProjectGroupWorker::GetName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151895)

Комментарий исходника

```
IOneSkyLocalizationServiceWorker interface
```

<a id="sym-151957"></a>

## FOneSkyShowProjectGroupWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 142 · prototype

```
bool FOneSkyShowProjectGroupWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151896)

<a id="sym-151958"></a>

## FOneSkyShowProjectGroupWorker::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 143 · function

```
bool FOneSkyShowProjectGroupWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 143–143

```
143 Возвращает true
```

<a id="sym-151959"></a>

## FOneSkyShowProjectGroupWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 144 · prototype

```
void FOneSkyShowProjectGroupWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-0152.md#sym-151897)

<a id="sym-151960"></a>

## FOneSkyCreateProjectGroupOperation::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 165 · function

```
FName FOneSkyCreateProjectGroupOperation::GetName() const
```

AST · строки 165–168

```
167 Возвращает "CreateProjectGroup"
```

<a id="sym-151961"></a>

## FOneSkyCreateProjectGroupOperation::GetInProgressString

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 170 · function

```
FText FOneSkyCreateProjectGroupOperation::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "OneSkyLocalizationService_CreateProjectGroupWorker", "Creating Project Group in OneSky...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает LOCTEXT("OneSkyLocalizationService_CreateProjectGroupWorker", "Creating Project Group in OneSky...")
```

<a id="sym-151962"></a>

## FOneSkyCreateProjectGroupOperation::FOneSkyCreateProjectGroupOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 175 · function

```
FOneSkyCreateProjectGroupOperation::FOneSkyCreateProjectGroupOperation()
```

AST · строки 175–175

```
175 Инициализирует — : InProjectGroupName(""), InProjectGroupBaseLocale("")
175 Пустое тело функции.
```

<a id="sym-151963"></a>

## FOneSkyCreateProjectGroupOperation::GetInProjectGroupName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 177 · function

```
FString FOneSkyCreateProjectGroupOperation::GetInProjectGroupName()
```

AST · строки 177–180

```
179 Возвращает InProjectGroupName
```

<a id="sym-151964"></a>

## FOneSkyCreateProjectGroupOperation::SetInProjectGroupName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 182 · function

```
void FOneSkyCreateProjectGroupOperation::SetInProjectGroupName(FString NewProjectGroupName)
```

Выполняет присваивание InProjectGroupName из NewProjectGroupName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–185

```
184 Записывает в InProjectGroupName значение NewProjectGroupName
```

<a id="sym-151965"></a>

## FOneSkyCreateProjectGroupOperation::GetInProjectGroupBaseLocale

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 187 · function

```
FString FOneSkyCreateProjectGroupOperation::GetInProjectGroupBaseLocale()
```

AST · строки 187–190

```
189 Возвращает InProjectGroupBaseLocale
```

<a id="sym-151966"></a>

## FOneSkyCreateProjectGroupOperation::SetInInProjectGroupBaseLocale

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 192 · function

```
void FOneSkyCreateProjectGroupOperation::SetInInProjectGroupBaseLocale(FString NewProjectGroupBaseLocale)
```

Выполняет присваивание InProjectGroupBaseLocale из NewProjectGroupBaseLocale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–195

```
194 Записывает в InProjectGroupBaseLocale значение NewProjectGroupBaseLocale
```

<a id="sym-151967"></a>

## FOneSkyCreateProjectGroupWorker::~FOneSkyCreateProjectGroupWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 207 · function

```
FOneSkyCreateProjectGroupWorker::~FOneSkyCreateProjectGroupWorker()
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-151968"></a>

## FOneSkyCreateProjectGroupWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 209 · prototype

```
FName FOneSkyCreateProjectGroupWorker::GetName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151898)

Комментарий исходника

```
IOneSkyLocalizationServiceWorker interface
```

<a id="sym-151969"></a>

## FOneSkyCreateProjectGroupWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 210 · prototype

```
bool FOneSkyCreateProjectGroupWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151899)

<a id="sym-151970"></a>

## FOneSkyCreateProjectGroupWorker::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 211 · function

```
bool FOneSkyCreateProjectGroupWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 211–211

```
211 Возвращает true
```

<a id="sym-151971"></a>

## FOneSkyCreateProjectGroupWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 212 · prototype

```
void FOneSkyCreateProjectGroupWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-0152.md#sym-151900)

<a id="sym-151972"></a>

## FOneSkyListProjectGroupLanguagesOperation::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 233 · function

```
FName FOneSkyListProjectGroupLanguagesOperation::GetName() const
```

AST · строки 233–236

```
235 Возвращает "ListProjectGroupLanguages"
```

<a id="sym-151973"></a>

## FOneSkyListProjectGroupLanguagesOperation::GetInProgressString

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 238 · function

```
FText FOneSkyListProjectGroupLanguagesOperation::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "OneSkyLocalizationService_ListProjectGroupLanguagesWorker", "Listing languages for Project Group in OneSky...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает LOCTEXT("OneSkyLocalizationService_ListProjectGroupLanguagesWorker", "Listing languages for Project Group in OneSky...")
```

<a id="sym-151974"></a>

## FOneSkyListProjectGroupLanguagesOperation::FOneSkyListProjectGroupLanguagesOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 243 · function

```
FOneSkyListProjectGroupLanguagesOperation::FOneSkyListProjectGroupLanguagesOperation()
```

AST · строки 243–243

```
243 Инициализирует — : InProjectGroupId(-1)
243 Пустое тело функции.
```

<a id="sym-151975"></a>

## FOneSkyListProjectGroupLanguagesOperation::GetInProjectGroupId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 245 · function

```
int32 FOneSkyListProjectGroupLanguagesOperation::GetInProjectGroupId()
```

AST · строки 245–248

```
247 Возвращает InProjectGroupId
```

<a id="sym-151976"></a>

## FOneSkyListProjectGroupLanguagesOperation::SetInProjectGroupId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 250 · function

```
void FOneSkyListProjectGroupLanguagesOperation::SetInProjectGroupId(int32 NewProjectGroupId)
```

Выполняет присваивание InProjectGroupId из NewProjectGroupId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–253

```
252 Записывает в InProjectGroupId значение NewProjectGroupId
```

<a id="sym-151977"></a>

## FOneSkyListProjectGroupLanguagesWorker::~FOneSkyListProjectGroupLanguagesWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 263 · function

```
FOneSkyListProjectGroupLanguagesWorker::~FOneSkyListProjectGroupLanguagesWorker()
```

AST · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-151978"></a>

## FOneSkyListProjectGroupLanguagesWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 265 · prototype

```
FName FOneSkyListProjectGroupLanguagesWorker::GetName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151901)

Комментарий исходника

```
IOneSkyLocalizationServiceWorker interface
```

<a id="sym-151979"></a>

## FOneSkyListProjectGroupLanguagesWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 266 · prototype

```
bool FOneSkyListProjectGroupLanguagesWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151902)

<a id="sym-151980"></a>

## FOneSkyListProjectGroupLanguagesWorker::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 267 · function

```
bool FOneSkyListProjectGroupLanguagesWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 267–267

```
267 Возвращает true
```

<a id="sym-151981"></a>

## FOneSkyListProjectGroupLanguagesWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 268 · prototype

```
void FOneSkyListProjectGroupLanguagesWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-0152.md#sym-151903)

<a id="sym-151982"></a>

## FOneSkyListProjectsInGroupOperation::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 289 · function

```
FName FOneSkyListProjectsInGroupOperation::GetName() const
```

AST · строки 289–292

```
291 Возвращает "ListProjectsInGroup"
```

<a id="sym-151983"></a>

## FOneSkyListProjectsInGroupOperation::GetInProgressString

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 294 · function

```
FText FOneSkyListProjectsInGroupOperation::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "OneSkyLocalizationService_ListProjectsInGroupWorker", "Listing Projects in Groups in OneSky...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает LOCTEXT("OneSkyLocalizationService_ListProjectsInGroupWorker", "Listing Projects in Groups in OneSky...")
```

<a id="sym-151984"></a>

## FOneSkyListProjectsInGroupOperation::FOneSkyListProjectsInGroupOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 299 · function

```
FOneSkyListProjectsInGroupOperation::FOneSkyListProjectsInGroupOperation()
```

AST · строки 299–299

```
299 Инициализирует — : InProjectGroupId(-1)
299 Пустое тело функции.
```

<a id="sym-151985"></a>

## FOneSkyListProjectsInGroupOperation::GetInProjectGroupId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 301 · function

```
int32 FOneSkyListProjectsInGroupOperation::GetInProjectGroupId()
```

AST · строки 301–304

```
303 Возвращает InProjectGroupId
```

<a id="sym-151986"></a>

## FOneSkyListProjectsInGroupOperation::SetInProjectGroupId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 306 · function

```
void FOneSkyListProjectsInGroupOperation::SetInProjectGroupId(int32 NewProjectGroupId)
```

Выполняет присваивание InProjectGroupId из NewProjectGroupId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–309

```
308 Записывает в InProjectGroupId значение NewProjectGroupId
```

<a id="sym-151987"></a>

## FOneSkyListProjectsInGroupWorker::~FOneSkyListProjectsInGroupWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 319 · function

```
FOneSkyListProjectsInGroupWorker::~FOneSkyListProjectsInGroupWorker()
```

AST · строки 319–319

```
319 Пустое тело функции.
```

<a id="sym-151988"></a>

## FOneSkyListProjectsInGroupWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 321 · prototype

```
FName FOneSkyListProjectsInGroupWorker::GetName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151904)

Комментарий исходника

```
IOneSkyLocalizationServiceWorker interface
```

<a id="sym-151989"></a>

## FOneSkyListProjectsInGroupWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 322 · prototype

```
bool FOneSkyListProjectsInGroupWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151905)

<a id="sym-151990"></a>

## FOneSkyListProjectsInGroupWorker::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 323 · function

```
bool FOneSkyListProjectsInGroupWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 323–323

```
323 Возвращает true
```

<a id="sym-151991"></a>

## FOneSkyListProjectsInGroupWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 324 · prototype

```
void FOneSkyListProjectsInGroupWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-0152.md#sym-151906)

<a id="sym-151992"></a>

## FOneSkyShowProjectOperation::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 344 · function

```
FName FOneSkyShowProjectOperation::GetName() const
```

AST · строки 344–347

```
346 Возвращает "ShowProject"
```

<a id="sym-151993"></a>

## FOneSkyShowProjectOperation::GetInProgressString

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 349 · function

```
FText FOneSkyShowProjectOperation::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "OneSkyLocalizationService_ShowProjectWorker", "Showing Project in OneSky...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает LOCTEXT("OneSkyLocalizationService_ShowProjectWorker", "Showing Project in OneSky...")
```

<a id="sym-151994"></a>

## FOneSkyShowProjectOperation::FOneSkyShowProjectOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 354 · function

```
FOneSkyShowProjectOperation::FOneSkyShowProjectOperation()
```

AST · строки 354–354

```
354 Инициализирует — : InProjectId(-1)
354 Пустое тело функции.
```

<a id="sym-151995"></a>

## FOneSkyShowProjectOperation::GetInProjectId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 356 · function

```
int32 FOneSkyShowProjectOperation::GetInProjectId()
```

AST · строки 356–359

```
358 Возвращает InProjectId
```

<a id="sym-151996"></a>

## FOneSkyShowProjectOperation::SetInProjectId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 361 · function

```
void FOneSkyShowProjectOperation::SetInProjectId(int32 NewProjectId)
```

Выполняет присваивание InProjectId из NewProjectId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 361–364

```
363 Записывает в InProjectId значение NewProjectId
```

<a id="sym-151997"></a>

## FOneSkyShowProjectWorker::~FOneSkyShowProjectWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 374 · function

```
FOneSkyShowProjectWorker::~FOneSkyShowProjectWorker()
```

AST · строки 374–374

```
374 Пустое тело функции.
```

<a id="sym-151998"></a>

## FOneSkyShowProjectWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 376 · prototype

```
FName FOneSkyShowProjectWorker::GetName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151907)

Комментарий исходника

```
IOneSkyLocalizationServiceWorker interface
```

<a id="sym-151999"></a>

## FOneSkyShowProjectWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 377 · prototype

```
bool FOneSkyShowProjectWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151908)

<a id="sym-152000"></a>

## FOneSkyShowProjectWorker::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 378 · function

```
bool FOneSkyShowProjectWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 378–378

```
378 Возвращает true
```

