# Записи 152001–153000

[По модулям](README.md) · [Предыдущий том](symbols-0152.md) · [Следующий том](symbols-0154.md)

<a id="sym-152001"></a>

## FOneSkyShowProjectWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 379 · prototype

```
void FOneSkyShowProjectWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-0152.md#sym-151909)

<a id="sym-152002"></a>

## FOneSkyCreateProjectOperation::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 401 · function

```
FName FOneSkyCreateProjectOperation::GetName() const
```

AST · строки 401–404

```
403 Возвращает "CreateProject"
```

<a id="sym-152003"></a>

## FOneSkyCreateProjectOperation::GetInProgressString

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 406 · function

```
FText FOneSkyCreateProjectOperation::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "OneSkyLocalizationService_CreateProjectWorker", "Creating Project in OneSky...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает LOCTEXT("OneSkyLocalizationService_CreateProjectWorker", "Creating Project in OneSky...")
```

<a id="sym-152004"></a>

## FOneSkyCreateProjectOperation::FOneSkyCreateProjectOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 411 · function

```
FOneSkyCreateProjectOperation::FOneSkyCreateProjectOperation()
```

AST · строки 411–411

```
411 Инициализирует — : InProjectGroupId(-1), InProjectType(""), InProjectName(""), InProjectDescription("")
411 Пустое тело функции.
```

<a id="sym-152005"></a>

## FOneSkyCreateProjectOperation::GetInProjectGroupName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 413 · function

```
FString FOneSkyCreateProjectOperation::GetInProjectGroupName()
```

AST · строки 413–416

```
415 Возвращает InProjectName
```

<a id="sym-152006"></a>

## FOneSkyCreateProjectOperation::SetInProjectGroupName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 418 · function

```
void FOneSkyCreateProjectOperation::SetInProjectGroupName(FString NewProjectName)
```

Выполняет присваивание InProjectName из NewProjectName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 418–421

```
420 Записывает в InProjectName значение NewProjectName
```

<a id="sym-152007"></a>

## FOneSkyCreateProjectOperation::GetInProjectDescription

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 423 · function

```
FString FOneSkyCreateProjectOperation::GetInProjectDescription()
```

AST · строки 423–426

```
425 Возвращает InProjectDescription
```

<a id="sym-152008"></a>

## FOneSkyCreateProjectOperation::SetInInProjectDescription

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 428 · function

```
void FOneSkyCreateProjectOperation::SetInInProjectDescription(FString NewProjectDescription)
```

Выполняет присваивание InProjectDescription из NewProjectDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 428–431

```
430 Записывает в InProjectDescription значение NewProjectDescription
```

<a id="sym-152009"></a>

## FOneSkyCreateProjectOperation::GetInProjectType

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 433 · function

```
FString FOneSkyCreateProjectOperation::GetInProjectType()
```

AST · строки 433–436

```
435 Возвращает InProjectType
```

<a id="sym-152010"></a>

## FOneSkyCreateProjectOperation::SetInInProjectType

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 438 · function

```
void FOneSkyCreateProjectOperation::SetInInProjectType(FString NewProjectType)
```

Выполняет присваивание InProjectType из NewProjectType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 438–441

```
440 Записывает в InProjectType значение NewProjectType
```

<a id="sym-152011"></a>

## FOneSkyCreateProjectOperation::GetInProjectGroupId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 443 · function

```
int32 FOneSkyCreateProjectOperation::GetInProjectGroupId()
```

AST · строки 443–446

```
445 Возвращает InProjectGroupId
```

<a id="sym-152012"></a>

## FOneSkyCreateProjectOperation::SetInProjectGroupId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 448 · function

```
void FOneSkyCreateProjectOperation::SetInProjectGroupId(int32 NewProjectGroupId)
```

Выполняет присваивание InProjectGroupId из NewProjectGroupId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 448–451

```
450 Записывает в InProjectGroupId значение NewProjectGroupId
```

<a id="sym-152013"></a>

## FOneSkyCreateProjectWorker::~FOneSkyCreateProjectWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 465 · function

```
FOneSkyCreateProjectWorker::~FOneSkyCreateProjectWorker()
```

AST · строки 465–465

```
465 Пустое тело функции.
```

<a id="sym-152014"></a>

## FOneSkyCreateProjectWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 467 · prototype

```
FName FOneSkyCreateProjectWorker::GetName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151910)

Комментарий исходника

```
IOneSkyLocalizationServiceWorker interface
```

<a id="sym-152015"></a>

## FOneSkyCreateProjectWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 468 · prototype

```
bool FOneSkyCreateProjectWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151911)

<a id="sym-152016"></a>

## FOneSkyCreateProjectWorker::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 469 · function

```
bool FOneSkyCreateProjectWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 469–469

```
469 Возвращает true
```

<a id="sym-152017"></a>

## FOneSkyCreateProjectWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 470 · prototype

```
void FOneSkyCreateProjectWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-0152.md#sym-151912)

<a id="sym-152018"></a>

## FOneSkyListProjectLanguagesOperation::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 492 · function

```
FName FOneSkyListProjectLanguagesOperation::GetName() const
```

AST · строки 492–495

```
494 Возвращает "ListProjectLanguages"
```

<a id="sym-152019"></a>

## FOneSkyListProjectLanguagesOperation::GetInProgressString

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 497 · function

```
FText FOneSkyListProjectLanguagesOperation::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "OneSkyLocalizationService_ListProjectLanguagesWorker", "Listing languages for Project in OneSky...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает LOCTEXT("OneSkyLocalizationService_ListProjectLanguagesWorker", "Listing languages for Project in OneSky...")
```

<a id="sym-152020"></a>

## FOneSkyListProjectLanguagesOperation::FOneSkyListProjectLanguagesOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 502 · function

```
FOneSkyListProjectLanguagesOperation::FOneSkyListProjectLanguagesOperation()
```

AST · строки 502–502

```
502 Инициализирует — : InProjectId(-1)
502 Пустое тело функции.
```

<a id="sym-152021"></a>

## FOneSkyListProjectLanguagesOperation::GetInProjectId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 504 · function

```
int32 FOneSkyListProjectLanguagesOperation::GetInProjectId()
```

AST · строки 504–507

```
506 Возвращает InProjectId
```

<a id="sym-152022"></a>

## FOneSkyListProjectLanguagesOperation::SetInProjectId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 509 · function

```
void FOneSkyListProjectLanguagesOperation::SetInProjectId(int32 NewProjectGroupId)
```

Выполняет присваивание InProjectId из NewProjectGroupId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 509–512

```
511 Записывает в InProjectId значение NewProjectGroupId
```

<a id="sym-152023"></a>

## FOneSkyListProjectLanguagesWorker::~FOneSkyListProjectLanguagesWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 522 · function

```
FOneSkyListProjectLanguagesWorker::~FOneSkyListProjectLanguagesWorker()
```

AST · строки 522–522

```
522 Пустое тело функции.
```

<a id="sym-152024"></a>

## FOneSkyListProjectLanguagesWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 524 · prototype

```
FName FOneSkyListProjectLanguagesWorker::GetName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151913)

Комментарий исходника

```
IOneSkyLocalizationServiceWorker interface
```

<a id="sym-152025"></a>

## FOneSkyListProjectLanguagesWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 525 · prototype

```
bool FOneSkyListProjectLanguagesWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151914)

<a id="sym-152026"></a>

## FOneSkyListProjectLanguagesWorker::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 526 · function

```
bool FOneSkyListProjectLanguagesWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 526–526

```
526 Возвращает true
```

<a id="sym-152027"></a>

## FOneSkyListProjectLanguagesWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 527 · prototype

```
void FOneSkyListProjectLanguagesWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-0152.md#sym-151915)

<a id="sym-152028"></a>

## FOneSkyTranslationStatusOperation::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 548 · function

```
FName FOneSkyTranslationStatusOperation::GetName() const
```

AST · строки 548–551

```
550 Возвращает "TranslationStatus"
```

<a id="sym-152029"></a>

## FOneSkyTranslationStatusOperation::GetInProgressString

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 553 · function

```
FText FOneSkyTranslationStatusOperation::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "OneSkyLocalizationService_TranslationStatus", "Retrieving the translation status for a file in a project in OneSky...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 553–556

```
555 Возвращает LOCTEXT("OneSkyLocalizationService_TranslationStatus", "Retrieving the translation status for a file in a project in OneSky...")
```

<a id="sym-152030"></a>

## FOneSkyTranslationStatusOperation::FOneSkyTranslationStatusOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 558 · function

```
FOneSkyTranslationStatusOperation::FOneSkyTranslationStatusOperation()
```

AST · строки 558–558

```
558 Инициализирует — : InProjectId(-1)
558 Пустое тело функции.
```

<a id="sym-152031"></a>

## FOneSkyTranslationStatusOperation::GetInProjectId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 560 · function

```
int32 FOneSkyTranslationStatusOperation::GetInProjectId()
```

AST · строки 560–563

```
562 Возвращает InProjectId
```

<a id="sym-152032"></a>

## FOneSkyTranslationStatusOperation::SetInProjectId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 565 · function

```
void FOneSkyTranslationStatusOperation::SetInProjectId(int32 NewProjectGroupId)
```

Выполняет присваивание InProjectId из NewProjectGroupId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 565–568

```
567 Записывает в InProjectId значение NewProjectGroupId
```

<a id="sym-152033"></a>

## FOneSkyTranslationStatusOperation::GetInFileName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 570 · function

```
FString FOneSkyTranslationStatusOperation::GetInFileName()
```

AST · строки 570–573

```
572 Возвращает InFileName
```

<a id="sym-152034"></a>

## FOneSkyTranslationStatusOperation::SetInFileName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 575 · function

```
void FOneSkyTranslationStatusOperation::SetInFileName(FString NewFileName)
```

Выполняет присваивание InFileName из NewFileName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 575–578

```
577 Записывает в InFileName значение NewFileName
```

<a id="sym-152035"></a>

## FOneSkyTranslationStatusOperation::GetInLocale

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 580 · function

```
FString FOneSkyTranslationStatusOperation::GetInLocale()
```

AST · строки 580–583

```
582 Возвращает InLocale
```

<a id="sym-152036"></a>

## FOneSkyTranslationStatusOperation::SetInLocale

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 585 · function

```
void FOneSkyTranslationStatusOperation::SetInLocale(FString NewLocale)
```

Выполняет присваивание InLocale из NewLocale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 585–588

```
587 Записывает в InLocale значение NewLocale
```

<a id="sym-152037"></a>

## FOneSkyTranslationStatusOperation::GetOutPercentComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 590 · function

```
FString FOneSkyTranslationStatusOperation::GetOutPercentComplete()
```

AST · строки 590–593

```
592 Возвращает OutPercentComplete
```

<a id="sym-152038"></a>

## FOneSkyTranslationStatusOperation::SetOutPercentComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 595 · function

```
void FOneSkyTranslationStatusOperation::SetOutPercentComplete(FString NewOutPercentComplete)
```

Выполняет присваивание OutPercentComplete из NewOutPercentComplete. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 595–598

```
597 Записывает в OutPercentComplete значение NewOutPercentComplete
```

<a id="sym-152039"></a>

## FOneSkyTranslationStatusWorker::~FOneSkyTranslationStatusWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 611 · function

```
FOneSkyTranslationStatusWorker::~FOneSkyTranslationStatusWorker()
```

AST · строки 611–611

```
611 Пустое тело функции.
```

<a id="sym-152040"></a>

## FOneSkyTranslationStatusWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 613 · prototype

```
FName FOneSkyTranslationStatusWorker::GetName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151916)

Комментарий исходника

```
IOneSkyLocalizationServiceWorker interface
```

<a id="sym-152041"></a>

## FOneSkyTranslationStatusWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 614 · prototype

```
bool FOneSkyTranslationStatusWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151917)

<a id="sym-152042"></a>

## FOneSkyTranslationStatusWorker::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 615 · function

```
bool FOneSkyTranslationStatusWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 615–615

```
615 Возвращает true
```

<a id="sym-152043"></a>

## FOneSkyTranslationStatusWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 616 · prototype

```
void FOneSkyTranslationStatusWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-0152.md#sym-151918)

<a id="sym-152044"></a>

## FOneSkyTranslationExportWorker::~FOneSkyTranslationExportWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 633 · function

```
FOneSkyTranslationExportWorker::~FOneSkyTranslationExportWorker()
```

AST · строки 633–633

```
633 Пустое тело функции.
```

<a id="sym-152045"></a>

## FOneSkyTranslationExportWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 635 · prototype

```
FName FOneSkyTranslationExportWorker::GetName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151919)

Комментарий исходника

```
IOneSkyLocalizationServiceWorker interface
```

<a id="sym-152046"></a>

## FOneSkyTranslationExportWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 636 · prototype

```
bool FOneSkyTranslationExportWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151920)

<a id="sym-152047"></a>

## FOneSkyTranslationExportWorker::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 637 · function

```
bool FOneSkyTranslationExportWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 637–637

```
637 Возвращает true
```

<a id="sym-152048"></a>

## FOneSkyTranslationExportWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 638 · prototype

```
void FOneSkyTranslationExportWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-0152.md#sym-151921)

<a id="sym-152049"></a>

## FOneSkyListUploadedFilesOperation::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 659 · function

```
FName FOneSkyListUploadedFilesOperation::GetName() const
```

AST · строки 659–662

```
661 Возвращает "ListUploadedFiles"
```

<a id="sym-152050"></a>

## FOneSkyListUploadedFilesOperation::GetInProgressString

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 664 · function

```
FText FOneSkyListUploadedFilesOperation::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "OneSkyLocalizationService_ListUploadedFilesWorker", "Listing Uploaded Files for a Project in OneSky...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–667

```
666 Возвращает LOCTEXT("OneSkyLocalizationService_ListUploadedFilesWorker", "Listing Uploaded Files for a Project in OneSky...")
```

<a id="sym-152051"></a>

## FOneSkyListUploadedFilesOperation::FOneSkyListUploadedFilesOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 669 · function

```
FOneSkyListUploadedFilesOperation::FOneSkyListUploadedFilesOperation()
```

AST · строки 669–669

```
669 Инициализирует — : InProjectId(-1), InStartPage(-1), InItemsPerPage(-1)
669 Пустое тело функции.
```

<a id="sym-152052"></a>

## FOneSkyListUploadedFilesOperation::SetInStartPage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 671 · function

```
void FOneSkyListUploadedFilesOperation::SetInStartPage(int32 NewStartPage)
```

Выполняет присваивание InStartPage из NewStartPage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 671–674

```
673 Записывает в InStartPage значение NewStartPage
```

<a id="sym-152053"></a>

## FOneSkyListUploadedFilesOperation::GetInStartPage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 676 · function

```
int32 FOneSkyListUploadedFilesOperation::GetInStartPage()
```

AST · строки 676–679

```
678 Возвращает InStartPage
```

<a id="sym-152054"></a>

## FOneSkyListUploadedFilesOperation::SetInItemsPerPage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 681 · function

```
void FOneSkyListUploadedFilesOperation::SetInItemsPerPage(int32 NewItemsPerPage)
```

Выполняет присваивание InItemsPerPage из NewItemsPerPage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 681–684

```
683 Записывает в InItemsPerPage значение NewItemsPerPage
```

<a id="sym-152055"></a>

## FOneSkyListUploadedFilesOperation::GetInItemsPerPage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 686 · function

```
int32 FOneSkyListUploadedFilesOperation::GetInItemsPerPage()
```

AST · строки 686–689

```
688 Возвращает InItemsPerPage
```

<a id="sym-152056"></a>

## FOneSkyListUploadedFilesOperation::GetInProjectId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 691 · function

```
int32 FOneSkyListUploadedFilesOperation::GetInProjectId()
```

AST · строки 691–694

```
693 Возвращает InProjectId
```

<a id="sym-152057"></a>

## FOneSkyListUploadedFilesOperation::SetInProjectId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 696 · function

```
void FOneSkyListUploadedFilesOperation::SetInProjectId(int32 NewProjectGroupId)
```

Выполняет присваивание InProjectId из NewProjectGroupId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 696–699

```
698 Записывает в InProjectId значение NewProjectGroupId
```

<a id="sym-152058"></a>

## FOneSkyListUploadedFilesWorker::~FOneSkyListUploadedFilesWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 711 · function

```
FOneSkyListUploadedFilesWorker::~FOneSkyListUploadedFilesWorker()
```

AST · строки 711–711

```
711 Пустое тело функции.
```

<a id="sym-152059"></a>

## FOneSkyListUploadedFilesWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 713 · prototype

```
FName FOneSkyListUploadedFilesWorker::GetName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151922)

Комментарий исходника

```
IOneSkyLocalizationServiceWorker interface
```

<a id="sym-152060"></a>

## FOneSkyListUploadedFilesWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 714 · prototype

```
bool FOneSkyListUploadedFilesWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151923)

<a id="sym-152061"></a>

## FOneSkyListUploadedFilesWorker::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 715 · function

```
bool FOneSkyListUploadedFilesWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 715–715

```
715 Возвращает true
```

<a id="sym-152062"></a>

## FOneSkyListUploadedFilesWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 716 · prototype

```
void FOneSkyListUploadedFilesWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-0152.md#sym-151924)

<a id="sym-152063"></a>

## FOneSkyUploadFileWorker::~FOneSkyUploadFileWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 733 · function

```
FOneSkyUploadFileWorker::~FOneSkyUploadFileWorker()
```

AST · строки 733–733

```
733 Пустое тело функции.
```

<a id="sym-152064"></a>

## FOneSkyUploadFileWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 735 · prototype

```
FName FOneSkyUploadFileWorker::GetName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151925)

Комментарий исходника

```
IOneSkyLocalizationServiceWorker interface
```

<a id="sym-152065"></a>

## FOneSkyUploadFileWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 736 · prototype

```
bool FOneSkyUploadFileWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151926)

<a id="sym-152066"></a>

## FOneSkyUploadFileWorker::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 737 · function

```
bool FOneSkyUploadFileWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 737–737

```
737 Возвращает true
```

<a id="sym-152067"></a>

## FOneSkyUploadFileWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 738 · prototype

```
void FOneSkyUploadFileWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-0152.md#sym-151927)

<a id="sym-152068"></a>

## FOneSkyListPhraseCollectionsOperation::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 759 · function

```
FName FOneSkyListPhraseCollectionsOperation::GetName() const
```

AST · строки 759–762

```
761 Возвращает "ListPhraseCollections"
```

<a id="sym-152069"></a>

## FOneSkyListPhraseCollectionsOperation::GetInProgressString

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 764 · function

```
FText FOneSkyListPhraseCollectionsOperation::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "OneSkyLocalizationService_ListPhraseCollections", "Listing Phrase Collections for a Project in OneSky...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 764–767

```
766 Возвращает LOCTEXT("OneSkyLocalizationService_ListPhraseCollections", "Listing Phrase Collections for a Project in OneSky...")
```

<a id="sym-152070"></a>

## FOneSkyListPhraseCollectionsOperation::FOneSkyListPhraseCollectionsOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 769 · function

```
FOneSkyListPhraseCollectionsOperation::FOneSkyListPhraseCollectionsOperation()
```

AST · строки 769–769

```
769 Инициализирует — : InProjectId(-1), InPage(-1), InItemsPerPage(-1)
769 Пустое тело функции.
```

<a id="sym-152071"></a>

## FOneSkyListPhraseCollectionsOperation::SetInPage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 771 · function

```
void FOneSkyListPhraseCollectionsOperation::SetInPage(int32 NewPage)
```

Выполняет присваивание InPage из NewPage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 771–774

```
773 Записывает в InPage значение NewPage
```

<a id="sym-152072"></a>

## FOneSkyListPhraseCollectionsOperation::GetInPage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 776 · function

```
int32 FOneSkyListPhraseCollectionsOperation::GetInPage()
```

AST · строки 776–779

```
778 Возвращает InPage
```

<a id="sym-152073"></a>

## FOneSkyListPhraseCollectionsOperation::SetInItemsPerPage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 781 · function

```
void FOneSkyListPhraseCollectionsOperation::SetInItemsPerPage(int32 NewItemsPerPage)
```

Выполняет присваивание InItemsPerPage из NewItemsPerPage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 781–784

```
783 Записывает в InItemsPerPage значение NewItemsPerPage
```

<a id="sym-152074"></a>

## FOneSkyListPhraseCollectionsOperation::GetInItemsPerPage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 786 · function

```
int32 FOneSkyListPhraseCollectionsOperation::GetInItemsPerPage()
```

AST · строки 786–789

```
788 Возвращает InItemsPerPage
```

<a id="sym-152075"></a>

## FOneSkyListPhraseCollectionsOperation::GetInProjectId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 791 · function

```
int32 FOneSkyListPhraseCollectionsOperation::GetInProjectId()
```

AST · строки 791–794

```
793 Возвращает InProjectId
```

<a id="sym-152076"></a>

## FOneSkyListPhraseCollectionsOperation::SetInProjectId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 796 · function

```
void FOneSkyListPhraseCollectionsOperation::SetInProjectId(int32 NewProjectGroupId)
```

Выполняет присваивание InProjectId из NewProjectGroupId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 796–799

```
798 Записывает в InProjectId значение NewProjectGroupId
```

<a id="sym-152077"></a>

## FOneSkyListPhraseCollectionsWorker::~FOneSkyListPhraseCollectionsWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 811 · function

```
FOneSkyListPhraseCollectionsWorker::~FOneSkyListPhraseCollectionsWorker()
```

AST · строки 811–811

```
811 Пустое тело функции.
```

<a id="sym-152078"></a>

## FOneSkyListPhraseCollectionsWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 813 · prototype

```
FName FOneSkyListPhraseCollectionsWorker::GetName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151928)

Комментарий исходника

```
IOneSkyLocalizationServiceWorker interface
```

<a id="sym-152079"></a>

## FOneSkyListPhraseCollectionsWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 814 · prototype

```
bool FOneSkyListPhraseCollectionsWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151929)

<a id="sym-152080"></a>

## FOneSkyListPhraseCollectionsWorker::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 815 · function

```
bool FOneSkyListPhraseCollectionsWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 815–815

```
815 Возвращает true
```

<a id="sym-152081"></a>

## FOneSkyListPhraseCollectionsWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 816 · prototype

```
void FOneSkyListPhraseCollectionsWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-0152.md#sym-151930)

<a id="sym-152082"></a>

## FOneSkyShowImportTaskOperation::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 837 · function

```
FName FOneSkyShowImportTaskOperation::GetName() const
```

AST · строки 837–840

```
839 Возвращает "ShowImportTask"
```

<a id="sym-152083"></a>

## FOneSkyShowImportTaskOperation::GetInProgressString

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 842 · function

```
FText FOneSkyShowImportTaskOperation::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "OneSkyLocalizationService_ShowImportTask", "Showing Import Task in OneSky...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 842–845

```
844 Возвращает LOCTEXT("OneSkyLocalizationService_ShowImportTask", "Showing Import Task in OneSky...")
```

<a id="sym-152084"></a>

## FOneSkyShowImportTaskOperation::FOneSkyShowImportTaskOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 847 · function

```
FOneSkyShowImportTaskOperation::FOneSkyShowImportTaskOperation()
```

AST · строки 847–847

```
847 Инициализирует — : InProjectId(-1)
847 Пустое тело функции.
```

<a id="sym-152085"></a>

## FOneSkyShowImportTaskOperation::GetInProjectId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 849 · function

```
int32 FOneSkyShowImportTaskOperation::GetInProjectId()
```

AST · строки 849–852

```
851 Возвращает InProjectId
```

<a id="sym-152086"></a>

## FOneSkyShowImportTaskOperation::SetInProjectId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 854 · function

```
void FOneSkyShowImportTaskOperation::SetInProjectId(int32 NewProjectId)
```

Выполняет присваивание InProjectId из NewProjectId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 854–857

```
856 Записывает в InProjectId значение NewProjectId
```

<a id="sym-152087"></a>

## FOneSkyShowImportTaskOperation::GetInImportId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 859 · function

```
int32 FOneSkyShowImportTaskOperation::GetInImportId()
```

AST · строки 859–862

```
861 Возвращает InImportId
```

<a id="sym-152088"></a>

## FOneSkyShowImportTaskOperation::SetInImportId

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 864 · function

```
void FOneSkyShowImportTaskOperation::SetInImportId(int32 NewImportId)
```

Выполняет присваивание InImportId из NewImportId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 864–867

```
866 Записывает в InImportId значение NewImportId
```

<a id="sym-152089"></a>

## FOneSkyShowImportTaskOperation::GetInExecutionDelayInSeconds

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 869 · function

```
int32 FOneSkyShowImportTaskOperation::GetInExecutionDelayInSeconds()
```

AST · строки 869–872

```
871 Возвращает InExecutionDelayInSeconds
```

<a id="sym-152090"></a>

## FOneSkyShowImportTaskOperation::SetInExecutionDelayInSeconds

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 874 · function

```
void FOneSkyShowImportTaskOperation::SetInExecutionDelayInSeconds(int32 NewInExecutionDelayInSeconds)
```

Выполняет присваивание InExecutionDelayInSeconds из NewInExecutionDelayInSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 874–877

```
876 Записывает в InExecutionDelayInSeconds значение NewInExecutionDelayInSeconds
```

<a id="sym-152091"></a>

## FOneSkyShowImportTaskOperation::GetInCreationTimestamp

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 879 · function

```
FDateTime FOneSkyShowImportTaskOperation::GetInCreationTimestamp()
```

AST · строки 879–882

```
881 Возвращает InCreationTimestamp
```

<a id="sym-152092"></a>

## FOneSkyShowImportTaskOperation::SetInCreationTimestamp

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 884 · function

```
void FOneSkyShowImportTaskOperation::SetInCreationTimestamp(FDateTime NewInCreationTimestamp)
```

Выполняет присваивание InCreationTimestamp из NewInCreationTimestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 884–887

```
886 Записывает в InCreationTimestamp значение NewInCreationTimestamp
```

<a id="sym-152093"></a>

## FOneSkyShowImportTaskWorker::~FOneSkyShowImportTaskWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 900 · function

```
FOneSkyShowImportTaskWorker::~FOneSkyShowImportTaskWorker()
```

AST · строки 900–900

```
900 Пустое тело функции.
```

<a id="sym-152094"></a>

## FOneSkyShowImportTaskWorker::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 902 · prototype

```
FName FOneSkyShowImportTaskWorker::GetName() const
```

[Разбор связанной реализации](symbols-0152.md#sym-151931)

Комментарий исходника

```
IOneSkyLocalizationServiceWorker interface
```

<a id="sym-152095"></a>

## FOneSkyShowImportTaskWorker::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 903 · prototype

```
bool FOneSkyShowImportTaskWorker::Execute(class FOneSkyLocalizationServiceCommand & InCommand)
```

[Разбор связанной реализации](symbols-0152.md#sym-151932)

<a id="sym-152096"></a>

## FOneSkyShowImportTaskWorker::UpdateStates

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 904 · function

```
bool FOneSkyShowImportTaskWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 904–904

```
904 Возвращает true
```

<a id="sym-152097"></a>

## FOneSkyShowImportTaskWorker::Query_HttpRequestComplete

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceOperations.h, строка 905 · prototype

```
void FOneSkyShowImportTaskWorker::Query_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-0152.md#sym-151933)

<a id="sym-152098"></a>

## FOneSkyLocalizationTargetEditorCommands::FOneSkyLocalizationTargetEditorCommands

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 41 · function

```
FOneSkyLocalizationTargetEditorCommands::FOneSkyLocalizationTargetEditorCommands()
```

AST · строки 41–44

```
42 Инициализирует — : TCommands<FOneSkyLocalizationTargetEditorCommands>("OneSkyLocalizationTargetEditor", NSLOCTEXT("OneSky", "OneSkyLocalizationTargetEditor", "OneSky Localization Target Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
43 Пустое тело функции.
```

<a id="sym-152099"></a>

## FOneSkyLocalizationTargetEditorCommands::RegisterCommands

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 52 · prototype

```
void FOneSkyLocalizationTargetEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0153.md#sym-152100)

Комментарий исходника

```
Initialize commands
```

<a id="sym-152100"></a>

## FOneSkyLocalizationTargetEditorCommands::RegisterCommands

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 55 · function

```
void FOneSkyLocalizationTargetEditorCommands::RegisterCommands()
```

AST · строки 55–61

```
57 Вызывает UI_COMMAND(ImportAllCulturesForTargetFromOneSky, "Import All Cultures from OneSky", "Imports translations for all cultures of this target to OneSky.", EUserInterfaceActionType::Button, FInputChord())
58 Вызывает UI_COMMAND(ExportAllCulturesForTargetToOneSky, "Export All Cultures to OneSky", "Exports translations for all cultures of this target to OneSky.", EUserInterfaceActionType::Button, FInputChord())
59 Вызывает UI_COMMAND(ImportAllTargetsAllCulturesForTargetSetFromOneSky, "Import All Targets from OneSky", "Imports translations for all cultures of all targets of this target set to OneSky.", EUserInterfaceActionType::Button, FInputChord())
60 Вызывает UI_COMMAND(ExportAllTargetsAllCulturesForTargetSetFromOneSky, "Export All Targets to OneSky", "Exports translations for all cultures of all targets of this target set to OneSky.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-152101"></a>

## FOneSkyLocalizationServiceProvider::Init

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 64 · function

```
void FOneSkyLocalizationServiceProvider::Init(bool bForceConnection)
```

AST · строки 64–70

```
67 Записывает в bServerAvailable значение true
69 Вызывает FOneSkyLocalizationTargetEditorCommands::Register()
```

<a id="sym-152102"></a>

## FOneSkyLocalizationServiceProvider::Close

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 73 · function

```
void FOneSkyLocalizationServiceProvider::Close()
```

AST · строки 73–86

```
75 Если ( PersistentConnection )
77   Вызывает PersistentConnection->Disconnect()
78   Операция — delete PersistentConnection
79   Записывает в PersistentConnection значение NULL
83 Вызывает StateCache.Empty()
85 Записывает в bServerAvailable значение false
```

<a id="sym-152103"></a>

## FOneSkyLocalizationServiceProvider::GetStateInternal

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 88 · function

```
TSharedRef<FOneSkyLocalizationServiceState,ESPMode::ThreadSafe> FOneSkyLocalizationServiceProvider::GetStateInternal(const FLocalizationServiceTranslationIdentifier & InTranslationId)
```

AST · строки 88–103

```
90 Объявляет — TSharedRef<FOneSkyLocalizationServiceState, ESPMode::ThreadSafe>* State = StateCache.Find(InTranslationId);
91 Если (State != NULL)
94   Возвращает (*State)
96 Иначе
99   Объявляет — TSharedRef<FOneSkyLocalizationServiceState, ESPMode::ThreadSafe> NewState = MakeShareable(new FOneSkyLocalizationServiceState(InTranslationId));
100   Вызывает StateCache.Add(InTranslationId, NewState)
101   Возвращает NewState
```

<a id="sym-152104"></a>

## FOneSkyLocalizationServiceProvider::GetStatusText

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 105 · function

```
FText FOneSkyLocalizationServiceProvider::GetStatusText() const
```

AST · строки 105–116

```
107 Объявляет — FOneSkyLocalizationServiceModule& OneSkyLocalizationService = FModuleManager::LoadModuleChecked<FOneSkyLocalizationServiceModule>( "OneSkyLocalizationService" );
108 Объявляет — const FOneSkyLocalizationServiceSettings& Settings = OneSkyLocalizationService.AccessSettings();
110 Объявляет — FFormatNamedArguments Args;
111 Вызывает Args.Add( TEXT("IsEnabled"), IsEnabled() ? LOCTEXT("Yes", "Yes") : LOCTEXT("No", "No") )
112 Вызывает Args.Add( TEXT("IsConnected"), (IsEnabled() && IsAvailable()) ? LOCTEXT("Yes", "Yes") : LOCTEXT("No", "No") )
113 Вызывает Args.Add( TEXT("ConnectionName"), FText::FromString( Settings.GetConnectionName() ) )
115 Возвращает FText::Format( LOCTEXT("OneSkyStatusText", "Enabled: {IsEnabled}\nConnected: {IsConnected}\nConnectionName: {ConnectionName}\n"), Args )
```

<a id="sym-152105"></a>

## FOneSkyLocalizationServiceProvider::IsEnabled

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 118 · function

```
bool FOneSkyLocalizationServiceProvider::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–121

```
120 Возвращает true
```

<a id="sym-152106"></a>

## FOneSkyLocalizationServiceProvider::IsAvailable

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 123 · function

```
bool FOneSkyLocalizationServiceProvider::IsAvailable() const
```

AST · строки 123–126

```
125 Возвращает bServerAvailable
```

<a id="sym-152107"></a>

## FOneSkyLocalizationServiceProvider::EstablishPersistentConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 128 · function

```
bool FOneSkyLocalizationServiceProvider::EstablishPersistentConnection()
```

AST · строки 128–149

```
130 Объявляет — FOneSkyLocalizationServiceModule& OneSkyLocalizationService = FModuleManager::LoadModuleChecked<FOneSkyLocalizationServiceModule>( "OneSkyLocalizationService" );
131 Объявляет — FOneSkyConnectionInfo ConnectionInfo = OneSkyLocalizationService.AccessSettings().GetConnectionInfo();
133 Объявляет — bool bIsValidConnection = false;
134 Если ( !PersistentConnection )
136   Записывает в PersistentConnection значение new FOneSkyConnection(ConnectionInfo)
139 Записывает в bIsValidConnection значение PersistentConnection->IsValidConnection()
140 Если ( !bIsValidConnection )
142   Операция — delete PersistentConnection
143   Записывает в PersistentConnection значение new FOneSkyConnection(ConnectionInfo)
144   Записывает в bIsValidConnection значение PersistentConnection->IsValidConnection()
147 Записывает в bServerAvailable значение bIsValidConnection
148 Возвращает bIsValidConnection
```

<a id="sym-152108"></a>

## FOneSkyLocalizationServiceProvider::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 151 · function

```
const FName & FOneSkyLocalizationServiceProvider::GetName() const
```

Границы Ctags · строки 151–154

```
153 Возвращает ProviderName
```

<a id="sym-152109"></a>

## FOneSkyLocalizationServiceProvider::GetDisplayName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 156 · function

```
const FText FOneSkyLocalizationServiceProvider::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "OneSkyLocalizationService", "OneSky Localization Service". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает LOCTEXT("OneSkyLocalizationService", "OneSky Localization Service")
```

<a id="sym-152110"></a>

## FOneSkyLocalizationServiceProvider::GetState

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 161 · function

```
ELocalizationServiceOperationCommandResult::Type FOneSkyLocalizationServiceProvider::GetState(const TArray<FLocalizationServiceTranslationIdentifier> & InTranslationIds,TArray<TSharedRef<ILocalizationServiceState,ESPMode::ThreadSafe>> & OutState,ELocalizationServiceCacheUsage::Type InStateCacheUsage)
```

AST · строки 161–198

```
163 Если (!IsEnabled())
165   Возвращает ELocalizationServiceOperationCommandResult::Failed
168 Если (InStateCacheUsage == ELocalizationServiceCacheUsage::ForceUpdate)
180 Цикл — for (TArray<FLocalizationServiceTranslationIdentifier>::TConstIterator It(InTranslationIds); It; It++)
182   Объявляет — TSharedRef<FOneSkyLocalizationServiceState, ESPMode::ThreadSafe>* State = StateCache.Find(*It);
183   Если (State != NULL)
186     Вызывает OutState.Add(*State)
188   Иначе
191     Объявляет — TSharedRef<FOneSkyLocalizationServiceState, ESPMode::ThreadSafe> NewState = MakeShareable(new FOneSkyLocalizationServiceState(*It));
192     Вызывает StateCache.Add(*It, NewState)
193     Вызывает OutState.Add(NewState)
197 Возвращает ELocalizationServiceOperationCommandResult::Succeeded
```

<a id="sym-152111"></a>

## FOneSkyLocalizationServiceProvider::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 200 · function

```
ELocalizationServiceOperationCommandResult::Type FOneSkyLocalizationServiceProvider::Execute(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation,const TArray<FLocalizationServiceTranslationIdentifier> & InTranslationIds,ELocalizationServiceOperationConcurrency::Type InConcurrency,const FLocalizationServiceOperationComplete & InOperationCompleteDelegate)
```

AST · строки 200–234

```
202 Если (!IsEnabled())
204   Возвращает ELocalizationServiceOperationCommandResult::Failed
208 Объявляет — TSharedPtr<IOneSkyLocalizationServiceWorker, ESPMode::ThreadSafe> Worker = CreateWorker(InOperation->GetName());
209 Если (!Worker.IsValid())
212   Объявляет — FFormatNamedArguments Arguments;
213   Вызывает Arguments.Add( TEXT("OperationName"), FText::FromName(InOperation->GetName()) )
214   Вызывает Arguments.Add( TEXT("ProviderName"), FText::FromName(GetName()) )
215   Вызывает FMessageLog("LocalizationService").Error(FText::Format(LOCTEXT("UnsupportedOperation", "Operation '{OperationName}' not supported by revision control provider '{ProviderName}'"), Arguments))
216   Возвращает ELocalizationServiceOperationCommandResult::Failed
220 Если (InConcurrency == ELocalizationServiceOperationConcurrency::Synchronous)
222   Объявляет — FOneSkyLocalizationServiceCommand* Command = new FOneSkyLocalizationServiceCommand(InOperation, Worker.ToSharedRef());
223   Записывает в Command->bAutoDelete значение false
224   Записывает в Command->OperationCompleteDelegate значение InOperationCompleteDelegate
225   Возвращает ExecuteSynchronousCommand(*Command, InOperation->GetInProgressString(), true)
227 Иначе
229   Объявляет — FOneSkyLocalizationServiceCommand* Command = new FOneSkyLocalizationServiceCommand(InOperation, Worker.ToSharedRef());
230   Записывает в Command->bAutoDelete значение true
231   Записывает в Command->OperationCompleteDelegate значение InOperationCompleteDelegate
232   Возвращает IssueCommand(*Command, false)
```

<a id="sym-152112"></a>

## FOneSkyLocalizationServiceProvider::CanCancelOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 236 · function

```
bool FOneSkyLocalizationServiceProvider::CanCancelOperation(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation) const
```

AST · строки 236–250

```
238 Цикл — for (int32 CommandIndex = 0; CommandIndex < CommandQueue.Num(); ++CommandIndex)
240   Объявляет — FOneSkyLocalizationServiceCommand& Command = *CommandQueue[CommandIndex];
241   Если (Command.Operation == InOperation)
243     Вызывает check(Command.bAutoDelete)
244     Возвращает true
249 Возвращает false
```

<a id="sym-152113"></a>

## FOneSkyLocalizationServiceProvider::CancelOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 252 · function

```
void FOneSkyLocalizationServiceProvider::CancelOperation(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation)
```

AST · строки 252–264

```
254 Цикл — for (int32 CommandIndex = 0; CommandIndex < CommandQueue.Num(); ++CommandIndex)
256   Объявляет — FOneSkyLocalizationServiceCommand& Command = *CommandQueue[CommandIndex];
257   Если (Command.Operation == InOperation)
259     Вызывает check(Command.bAutoDelete)
260     Вызывает Command.Cancel()
261     Завершает вызов без значения
```

<a id="sym-152114"></a>

## FOneSkyLocalizationServiceProvider::OutputCommandMessages

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 266 · function

```
void FOneSkyLocalizationServiceProvider::OutputCommandMessages(const FOneSkyLocalizationServiceCommand & InCommand) const
```

AST · строки 266–279

```
268 Объявляет — FMessageLog LocalizationServiceLog("LocalizationService");
270 Цикл — for (int32 ErrorIndex = 0; ErrorIndex < InCommand.ErrorMessages.Num(); ++ErrorIndex)
272   Вызывает LocalizationServiceLog.Error(InCommand.ErrorMessages[ErrorIndex])
275 Цикл — for (int32 InfoIndex = 0; InfoIndex < InCommand.InfoMessages.Num(); ++InfoIndex)
277   Вызывает LocalizationServiceLog.Info(InCommand.InfoMessages[InfoIndex])
```

<a id="sym-152115"></a>

## FOneSkyLocalizationServiceProvider::Tick

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 281 · function

```
void FOneSkyLocalizationServiceProvider::Tick()
```

AST · строки 281–343

```
283 Объявляет — bool bStatesUpdated = false;
285 Цикл с условием — while (!ShowImportTaskQueue.IsEmpty())
287   Объявляет — FShowImportTaskQueueItem ImportTaskItem;
288   Вызывает ShowImportTaskQueue.Dequeue(ImportTaskItem)
289   Объявляет — TSharedRef<FOneSkyShowImportTaskOperation, ESPMode::ThreadSafe> ShowImportTaskOperation = ILocalizationServiceOperation::Create<FOneSkyShowImportTaskOperation>();
290   Вызывает ShowImportTaskOperation->SetInProjectId(ImportTaskItem.ProjectId)
291   Вызывает ShowImportTaskOperation->SetInImportId(ImportTaskItem.ImportId)
292   Вызывает ShowImportTaskOperation->SetInExecutionDelayInSeconds(ImportTaskItem.ExecutionDelayInSeconds)
293   Вызывает ShowImportTaskOperation->SetInCreationTimestamp(ImportTaskItem.CreatedTimestamp)
294   Вызывает FOneSkyLocalizationServiceModule::Get().GetProvider().Execute(ShowImportTaskOperation, TArray<FLocalizationServiceTranslationIdentifier>(), ELocalizationServiceOperationConcurrency::Asynchronous)
297 Цикл — for (int32 CommandIndex = 0; CommandIndex < CommandQueue.Num(); ++CommandIndex)
299   Объявляет — FOneSkyLocalizationServiceCommand& Command = *CommandQueue[CommandIndex];
300   Если (Command.bExecuteProcessed)
303     Вызывает CommandQueue.RemoveAt(CommandIndex)
306     Записывает в bServerAvailable значение !Command.bConnectionDropped || Command.bCancelled
309     Обновляет bStatesUpdated операцией |= с Command.Worker->UpdateStates()
312     Вызывает OutputCommandMessages(Command)
315     Объявляет — ELocalizationServiceOperationCommandResult::Type Result = ELocalizationServiceOperationCommandResult::Failed;
316     Если (Command.bCommandSuccessful)
318       Записывает в Result значение ELocalizationServiceOperationCommandResult::Succeeded
320     Иначе
320       Если (Command.bCancelled)
322         Записывает в Result значение ELocalizationServiceOperationCommandResult::Cancelled
324     Вызывает Command.OperationCompleteDelegate.ExecuteIfBound(Command.Operation, Result)
327     Если (Command.bAutoDelete)
330       Операция — delete &Command
335     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-152116"></a>

## PublicKeyChanged

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 345 · function

```
void PublicKeyChanged(const FText & NewText,ETextCommit::Type CommitType)
```

AST · строки 345–349

```
347 Вызывает FOneSkyLocalizationServiceModule::Get().AccessSettings().SetApiKey(NewText.ToString())
348 Вызывает FOneSkyLocalizationServiceModule::Get().AccessSettings().SaveSettings()
```

<a id="sym-152117"></a>

## SecretKeyChanged

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 351 · function

```
void SecretKeyChanged(const FText & NewText,ETextCommit::Type CommitType)
```

AST · строки 351–355

```
353 Вызывает FOneSkyLocalizationServiceModule::Get().AccessSettings().SetApiSecret(NewText.ToString())
354 Вызывает FOneSkyLocalizationServiceModule::Get().AccessSettings().SaveSettings()
```

<a id="sym-152118"></a>

## SaveSecretKeyChanged

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 357 · function

```
void SaveSecretKeyChanged(ECheckBoxState CheckBoxState)
```

AST · строки 357–361

```
359 Вызывает FOneSkyLocalizationServiceModule::Get().AccessSettings().SetSaveSecretKey(CheckBoxState == ECheckBoxState::Checked)
360 Вызывает FOneSkyLocalizationServiceModule::Get().AccessSettings().SaveSettings()
```

<a id="sym-152119"></a>

## FOneSkyLocalizationServiceProvider::CustomizeSettingsDetails

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 364 · function

```
void FOneSkyLocalizationServiceProvider::CustomizeSettingsDetails(IDetailCategoryBuilder & DetailCategoryBuilder) const
```

AST · строки 364–408

```
366 Объявляет — FOneSkyConnectionInfo ConnectionInfo = FOneSkyLocalizationServiceModule::Get().AccessSettings().GetConnectionInfo();
367 Объявляет — FText PublicKeyText = LOCTEXT("OneSkyPublicKeyLabel", "OneSky API Public Key");
368 Объявляет — FDetailWidgetRow& PublicKeyRow = DetailCategoryBuilder.AddCustomRow(PublicKeyText);
369 Операция — PublicKeyRow.NameContent() [ SNew(STextBlock) .Text(PublicKeyText) ]
374 Операция — PublicKeyRow.ValueContent() [ SNew(SEditableTextBox) .OnTextCommitted(FOnTextCommitted::CreateStatic(&PublicKeyChanged)) .Text(FText::FromString(ConnectionInfo.ApiKey)) ]
381 Объявляет — FText SecretKeyText = LOCTEXT("OneSkySecretKeyLabel", "OneSky API Secret Key");
382 Объявляет — FDetailWidgetRow& SecretKeyRow = DetailCategoryBuilder.AddCustomRow(SecretKeyText);
383 Операция — SecretKeyRow.NameContent() [ SNew(STextBlock) .Text(SecretKeyText) ]
388 Операция — SecretKeyRow.ValueContent() [ SNew(SEditableTextBox) .OnTextCommitted(FOnTextCommitted::CreateStatic(&SecretKeyChanged)) .Text(FText::FromString(ConnectionInfo.ApiSecret)) ]
395 Объявляет — FText SaveSecretKeyText = LOCTEXT("OneSkySaveSecret", "Remember Secret Key (WARNING: saved unencrypted)");
396 Объявляет — FDetailWidgetRow& SaveSecretKeyRow = DetailCategoryBuilder.AddCustomRow(SaveSecretKeyText);
397 Операция — SaveSecretKeyRow.NameContent() [ SNew(STextBlock) .Text(SaveSecretKeyText) ]
402 Операция — SaveSecretKeyRow.ValueContent() [ SNew(SCheckBox) .IsChecked(FOneSkyLocalizationServiceModule::Get().AccessSettings().GetSaveSecretKey() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(FOnCheckStateChanged::CreateStatic(&SaveSecretKeyChanged)) ]
```

<a id="sym-152120"></a>

## ProjectChanged

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 410 · function

```
void ProjectChanged(const FText & NewText,ETextCommit::Type CommitType,FGuid TargetGuid)
```

AST · строки 410–421

```
412 Объявляет — FOneSkyLocalizationTargetSetting* Settings = FOneSkyLocalizationServiceModule::Get().AccessSettings().GetSettingsForTarget(TargetGuid, true);
413 Объявляет — int32 NewProjectId = INDEX_NONE;
414 Объявляет — FString StringId = NewText.ToString();
416 Если (StringId.IsNumeric())
418   Записывает в NewProjectId значение FCString::Atoi(*StringId)
420 Вызывает FOneSkyLocalizationServiceModule::Get().AccessSettings().SetSettingsForTarget(TargetGuid, NewProjectId, Settings->OneSkyFileName)
```

<a id="sym-152121"></a>

## FileNameChanged

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 423 · function

```
void FileNameChanged(const FText & NewText,ETextCommit::Type CommitType,FGuid TargetGuid)
```

AST · строки 423–427

```
425 Объявляет — FOneSkyLocalizationTargetSetting* Settings = FOneSkyLocalizationServiceModule::Get().AccessSettings().GetSettingsForTarget(TargetGuid, true);
426 Вызывает FOneSkyLocalizationServiceModule::Get().AccessSettings().SetSettingsForTarget(TargetGuid, Settings->OneSkyProjectId, NewText.ToString())
```

<a id="sym-152122"></a>

## FOneSkyLocalizationServiceProvider::CustomizeTargetDetails

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 429 · function

```
void FOneSkyLocalizationServiceProvider::CustomizeTargetDetails(IDetailCategoryBuilder & DetailCategoryBuilder,TWeakObjectPtr<ULocalizationTarget> LocalizationTarget) const
```

AST · строки 429–476

```
431 Если (!LocalizationTarget.IsValid())
433   Завершает вызов без значения
436 Объявляет — FOneSkyLocalizationTargetSetting* Settings = FOneSkyLocalizationServiceModule::Get().AccessSettings().GetSettingsForTarget(LocalizationTarget->Settings.Guid, true);
438 Объявляет — FText ProjectText = LOCTEXT("OneSkyProjectIdLabel", "OneSky Project ID");
439 Объявляет — FDetailWidgetRow& ProjectRow = DetailCategoryBuilder.AddCustomRow(ProjectText);
440 Операция — ProjectRow.NameContent() [ SNew(STextBlock) .Text(ProjectText) ]
445 Операция — ProjectRow.ValueContent() [ SNew(SEditableTextBox) .OnTextCommitted(FOnTextCommitted::CreateStatic(&ProjectChanged, LocalizationTarget->Settings.Guid)) .Text_Lambda([Settings] { int32 SavedProjectId = Settings->OneSkyProjectId; if (SavedProjectId >= 0) { return (const FText&) FText::FromString(FString::FromInt(SavedProjectId)); } // Show empty string if value is default (-1) return FText::GetEmpty(); } ) ]
463 Объявляет — FText FileText = LOCTEXT("OneSkyFileNameLabel", "OneSky File Name");
464 Объявляет — FDetailWidgetRow& FileNameRow = DetailCategoryBuilder.AddCustomRow(FileText);
465 Операция — FileNameRow.NameContent() [ SNew(STextBlock) .Text(FileText) ]
470 Операция — FileNameRow.ValueContent() [ SNew(SEditableTextBox) .OnTextCommitted(FOnTextCommitted::CreateStatic(&FileNameChanged, LocalizationTarget->Settings.Guid)) .Text(FText::FromString(Settings->OneSkyFileName)) ]
```

<a id="sym-152123"></a>

## FOneSkyLocalizationServiceProvider::CustomizeTargetDetails::__anon21e661a80102

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 450 · function

```
FOneSkyLocalizationServiceProvider::CustomizeTargetDetails::__anon21e661a80102
```

Лямбда AST · строки 450–459

```
449 Захват лямбды — [Settings]
451 Объявляет — int32 SavedProjectId = Settings->OneSkyProjectId;
452 Если (SavedProjectId >= 0)
454   Возвращает (const FText&) FText::FromString(FString::FromInt(SavedProjectId))
458 Возвращает FText::GetEmpty()
```

<a id="sym-152124"></a>

## FOneSkyLocalizationServiceProvider::CustomizeTargetToolbar

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 478 · function

```
void FOneSkyLocalizationServiceProvider::CustomizeTargetToolbar(TSharedRef<FExtender> & MenuExtender,TWeakObjectPtr<ULocalizationTarget> LocalizationTarget) const
```

AST · строки 478–485

```
480 Объявляет — const TSharedRef< FUICommandList > CommandList = MakeShareable(new FUICommandList);
482 Вызывает MenuExtender->AddToolBarExtension("LocalizationService", EExtensionHook::First, CommandList, FToolBarExtensionDelegate::CreateRaw(const_cast<FOneSkyLocalizationServiceProvider*>(this), &FOneSkyLocalizationServiceProvider::AddTargetToolbarButtons, LocalizationTarget, CommandList))
```

<a id="sym-152125"></a>

## FOneSkyLocalizationServiceProvider::AddTargetToolbarButtons

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 487 · function

```
void FOneSkyLocalizationServiceProvider::AddTargetToolbarButtons(FToolBarBuilder & ToolbarBuilder,TWeakObjectPtr<ULocalizationTarget> InLocalizationTarget,TSharedRef<FUICommandList> CommandList)
```

AST · строки 487–499

```
489 Объявляет — bool bIsTargetSet = false;
490 Вызывает CommandList->MapAction(FOneSkyLocalizationTargetEditorCommands::Get().ImportAllCulturesForTargetFromOneSky, FExecuteAction::CreateRaw(this, &FOneSkyLocalizationServiceProvider::ImportAllCulturesForTargetFromOneSky, InLocalizationTarget, bIsTargetSet))
491 Вызывает ToolbarBuilder.AddToolBarButton(FOneSkyLocalizationTargetEditorCommands::Get().ImportAllCulturesForTargetFromOneSky, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TranslationEditor.ImportLatestFromLocalizationService"))
494 Если (!InLocalizationTarget->IsMemberOfEngineTargetSet())
496   Вызывает CommandList->MapAction(FOneSkyLocalizationTargetEditorCommands::Get().ExportAllCulturesForTargetToOneSky, FExecuteAction::CreateRaw(this, &FOneSkyLocalizationServiceProvider::ExportAllCulturesForTargetToOneSky, InLocalizationTarget, bIsTargetSet))
497   Вызывает ToolbarBuilder.AddToolBarButton(FOneSkyLocalizationTargetEditorCommands::Get().ExportAllCulturesForTargetToOneSky, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TranslationEditor.ImportLatestFromLocalizationService"))
```

<a id="sym-152126"></a>

## FOneSkyLocalizationServiceProvider::CustomizeTargetSetToolbar

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 501 · function

```
void FOneSkyLocalizationServiceProvider::CustomizeTargetSetToolbar(TSharedRef<FExtender> & MenuExtender,TWeakObjectPtr<ULocalizationTargetSet> InLocalizationTargetSet) const
```

AST · строки 501–508

```
503 Объявляет — const TSharedRef< FUICommandList > CommandList = MakeShareable(new FUICommandList);
505 Вызывает MenuExtender->AddToolBarExtension("LocalizationService", EExtensionHook::First, CommandList, FToolBarExtensionDelegate::CreateRaw(const_cast<FOneSkyLocalizationServiceProvider*>(this), &FOneSkyLocalizationServiceProvider::AddTargetSetToolbarButtons, InLocalizationTargetSet, CommandList))
```

<a id="sym-152127"></a>

## FOneSkyLocalizationServiceProvider::AddTargetSetToolbarButtons

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 510 · function

```
void FOneSkyLocalizationServiceProvider::AddTargetSetToolbarButtons(FToolBarBuilder & ToolbarBuilder,TWeakObjectPtr<ULocalizationTargetSet> InLocalizationTargetSet,TSharedRef<FUICommandList> CommandList)
```

AST · строки 510–521

```
512 Вызывает CommandList->MapAction(FOneSkyLocalizationTargetEditorCommands::Get().ImportAllTargetsAllCulturesForTargetSetFromOneSky, FExecuteAction::CreateRaw(this, &FOneSkyLocalizationServiceProvider::ImportAllTargetsForTargetSetFromOneSky, InLocalizationTargetSet))
513 Вызывает ToolbarBuilder.AddToolBarButton(FOneSkyLocalizationTargetEditorCommands::Get().ImportAllTargetsAllCulturesForTargetSetFromOneSky, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TranslationEditor.ImportLatestFromLocalizationService"))
516 Если (InLocalizationTargetSet.IsValid() && InLocalizationTargetSet->TargetObjects.Num() > 0 && !(InLocalizationTargetSet->TargetObjects[0]->IsMemberOfEngineTargetSet()))
518   Вызывает CommandList->MapAction(FOneSkyLocalizationTargetEditorCommands::Get().ExportAllTargetsAllCulturesForTargetSetFromOneSky, FExecuteAction::CreateRaw(this, &FOneSkyLocalizationServiceProvider::ExportAllTargetsForTargetSetToOneSky, InLocalizationTargetSet))
519   Вызывает ToolbarBuilder.AddToolBarButton(FOneSkyLocalizationTargetEditorCommands::Get().ExportAllTargetsAllCulturesForTargetSetFromOneSky, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TranslationEditor.ImportLatestFromLocalizationService"))
```

<a id="sym-152128"></a>

## FOneSkyLocalizationServiceProvider::CreateWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 526 · function

```
TSharedPtr<IOneSkyLocalizationServiceWorker,ESPMode::ThreadSafe> FOneSkyLocalizationServiceProvider::CreateWorker(const FName & InOperationName) const
```

AST · строки 526–535

```
528 Объявляет — const FGetOneSkyLocalizationServiceWorker* Operation = WorkersMap.Find(InOperationName);
529 Если (Operation != NULL)
531   Возвращает Operation->Execute()
534 Возвращает NULL
```

<a id="sym-152129"></a>

## FOneSkyLocalizationServiceProvider::RegisterWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 537 · function

```
void FOneSkyLocalizationServiceProvider::RegisterWorker(const FName & InName,const FGetOneSkyLocalizationServiceWorker & InDelegate)
```

Передаёт управление WorkersMap.Add с аргументами  InName, InDelegate . Сам вызов записан как отдельная инструкция.

AST · строки 537–540

```
539 Вызывает WorkersMap.Add( InName, InDelegate )
```

<a id="sym-152130"></a>

## FOneSkyLocalizationServiceProvider::ExecuteSynchronousCommand

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 542 · function

```
ELocalizationServiceOperationCommandResult::Type FOneSkyLocalizationServiceProvider::ExecuteSynchronousCommand(FOneSkyLocalizationServiceCommand & InCommand,const FText & Task,bool bSuppressResponseMsg)
```

AST · строки 542–592

```
544 Объявляет — ELocalizationServiceOperationCommandResult::Type Result = ELocalizationServiceOperationCommandResult::Failed;
546 Операция — struct Local { static void CancelCommand(FOneSkyLocalizationServiceCommand* InControlCommand) { InControlCommand->Cancel(); } }
558 Вызывает IssueCommand( InCommand, false )
561 Цикл с условием — while(CommandQueue.Num() > 0)
564   Вызывает Tick()
569   Вызывает FPlatformProcess::Sleep(0.01f)
572 Если (InCommand.bCommandSuccessful)
574   Записывает в Result значение ELocalizationServiceOperationCommandResult::Succeeded
576 Иначе
576   Если (InCommand.bCancelled)
578     Записывает в Result значение ELocalizationServiceOperationCommandResult::Cancelled
582 Если (!InCommand.bCancelled && Result != ELocalizationServiceOperationCommandResult::Succeeded && !bSuppressResponseMsg)
584   Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("OneSky_ServerUnresponsive", "OneSky server is unresponsive. Please check your connection and try again.") )
588 Вызывает check(!InCommand.bAutoDelete)
589 Операция — delete &InCommand
591 Возвращает Result
```

<a id="sym-152131"></a>

## FOneSkyLocalizationServiceProvider::ExecuteSynchronousCommand::Local::CancelCommand

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 548 · function

```
void FOneSkyLocalizationServiceProvider::ExecuteSynchronousCommand::Local::CancelCommand(FOneSkyLocalizationServiceCommand * InControlCommand)
```

Передаёт управление InControlCommand->Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 548–551

```
550 Вызывает InControlCommand->Cancel()
```

<a id="sym-152132"></a>

## FOneSkyLocalizationServiceProvider::IssueCommand

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 594 · function

```
ELocalizationServiceOperationCommandResult::Type FOneSkyLocalizationServiceProvider::IssueCommand(FOneSkyLocalizationServiceCommand & InCommand,const bool bSynchronous)
```

AST · строки 594–617

```
596 Если ( !bSynchronous && GThreadPool != NULL )
599   Вызывает GThreadPool->AddQueuedWork(&InCommand)
600   Вызывает CommandQueue.Add(&InCommand)
601   Возвращает ELocalizationServiceOperationCommandResult::Succeeded
603 Иначе
605   Записывает в InCommand.bCommandSuccessful значение InCommand.DoWork()
607   Вызывает InCommand.Worker->UpdateStates()
609   Вызывает OutputCommandMessages(InCommand)
612   Объявляет — ELocalizationServiceOperationCommandResult::Type Result = InCommand.bCommandSuccessful ? ELocalizationServiceOperationCommandResult::Succeeded : ELocalizationServiceOperationCommandResult::Failed;
613   Вызывает InCommand.OperationCompleteDelegate.ExecuteIfBound(InCommand.Operation, Result)
615   Возвращает Result
```

<a id="sym-152133"></a>

## FOneSkyLocalizationServiceProvider::ImportAllCulturesForTargetFromOneSky

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 620 · function

```
void FOneSkyLocalizationServiceProvider::ImportAllCulturesForTargetFromOneSky(TWeakObjectPtr<ULocalizationTarget> LocalizationTarget,bool bIsTargetSet)
```

AST · строки 620–652

```
622 Вызывает check(LocalizationTarget.IsValid())
624 Если (!bIsTargetSet)
626   Вызывает GWarn->BeginSlowTask(LOCTEXT("ImportingFromLocalizationService", "Importing Latest from Localization Service..."), true)
629 Объявляет — FString EngineOrGamePath = LocalizationTarget->IsMemberOfEngineTargetSet() ? "Engine" : "Game";
631 Перебор — for (FCultureStatistics CultureStats : LocalizationTarget->Settings.SupportedCulturesStatistics)
633   Объявляет — ILocalizationServiceProvider& Provider = ILocalizationServiceModule::Get().GetProvider();
634   Объявляет — TSharedRef<FDownloadLocalizationTargetFile, ESPMode::ThreadSafe> DownloadTargetFileOp = ILocalizationServiceOperation::Create<FDownloadLocalizationTargetFile>();
635   Вызывает DownloadTargetFileOp->SetInTargetGuid(LocalizationTarget->Settings.Guid)
636   Вызывает DownloadTargetFileOp->SetInLocale(CultureStats.CultureName)
639   Объявляет — FString Path = FPaths::ProjectSavedDir() / "Temp" / EngineOrGamePath / LocalizationTarget->Settings.Name / CultureStats.CultureName / LocalizationTarget->Settings.Name + ".po";
640   Вызывает FPaths::MakePathRelativeTo(Path, *FPaths::ProjectDir())
641   Вызывает DownloadTargetFileOp->SetInRelativeOutputFilePathAndName(Path)
643   Вызывает FilesDownloadingForImportFromOneSky.Add(Path)
644   Объявляет — IPlatformFile &PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
646   Вызывает PlatformFile.DeleteFile(*Path)
648   Объявляет — auto OperationCompleteDelegate = FLocalizationServiceOperationComplete::CreateRaw(this, &FOneSkyLocalizationServiceProvider::ImportCultureForTargetFromOneSky_Callback, bIsTargetSet);
650   Вызывает Provider.Execute(DownloadTargetFileOp, TArray<FLocalizationServiceTranslationIdentifier>(), ELocalizationServiceOperationConcurrency::Asynchronous, OperationCompleteDelegate)
```

<a id="sym-152134"></a>

## FOneSkyLocalizationServiceProvider::ImportCultureForTargetFromOneSky_Callback

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 656 · function

```
void FOneSkyLocalizationServiceProvider::ImportCultureForTargetFromOneSky_Callback(const FLocalizationServiceOperationRef & Operation,ELocalizationServiceOperationCommandResult::Type Result,bool bIsTargetSet)
```

AST · строки 656–776

```
658 Объявляет — TSharedPtr<FDownloadLocalizationTargetFile, ESPMode::ThreadSafe> DownloadLocalizationTargetOp = StaticCastSharedRef<FDownloadLocalizationTargetFile>(Operation);
659 Объявляет — bool bError = !(Result == ELocalizationServiceOperationCommandResult::Succeeded);
660 Объявляет — FText ErrorText = FText::GetEmpty();
661 Объявляет — FGuid InTargetGuid;
662 Объявляет — FString InLocale;
663 Объявляет — FString InRelativeOutputFilePathAndName;
664 Объявляет — FString AbsoluteFilePathAndName;
665 Объявляет — FString TargetName;
666 Объявляет — ULocalizationTarget* Target = nullptr;
667 Объявляет — bool bFinishedDownloading = false;
668 Если (DownloadLocalizationTargetOp.IsValid())
670   Записывает в ErrorText значение DownloadLocalizationTargetOp->GetOutErrorText()
672   Записывает в InTargetGuid значение DownloadLocalizationTargetOp->GetInTargetGuid()
673   Записывает в InLocale значение DownloadLocalizationTargetOp->GetInLocale()
674   Записывает в InRelativeOutputFilePathAndName значение DownloadLocalizationTargetOp->GetInRelativeOutputFilePathAndName()
676   Записывает в TargetName значение FPaths::GetBaseFilename(InRelativeOutputFilePathAndName)
677   Объявляет — FString EngineOrGamePath = FPaths::GetBaseFilename(FPaths::GetPath(FPaths::GetPath(FPaths::GetPath(InRelativeOutputFilePathAndName))));
678   Объявляет — bool bIsEngineTarget = EngineOrGamePath == "Engine";
679   Записывает в Target значение ILocalizationModule::Get().GetLocalizationTargetByName(TargetName, bIsEngineTarget)
682   Вызывает FilesDownloadingForImportFromOneSky.Remove(InRelativeOutputFilePathAndName)
684   Объявляет — int32 TotalNumber = 0;
685   Если (bIsTargetSet)
687     Перебор — for (ULocalizationTarget* LocalizationTarget : Target->GetOuterULocalizationTargetSet()->TargetObjects)
689       Обновляет TotalNumber операцией += с LocalizationTarget->Settings.SupportedCulturesStatistics.Num()
692   Иначе
694     Записывает в TotalNumber значение Target->Settings.SupportedCulturesStatistics.Num()
698   Вызывает GWarn->StatusUpdate(TotalNumber - FilesDownloadingForImportFromOneSky.Num(), TotalNumber, LOCTEXT("DownloadingFilesFromLocalizationService", "Downloading Files from Localization Service..."))
702   Записывает в AbsoluteFilePathAndName значение FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / InRelativeOutputFilePathAndName)
705   Если (FilesDownloadingForImportFromOneSky.Num() == 0)
707     Вызывает GWarn->StatusUpdate(100, 100, LOCTEXT("ImportFromLocalizationServiceFinished", "Import from Localization Service Complete!"))
708     Вызывает GWarn->EndSlowTask()
709     Записывает в bFinishedDownloading значение true
712 Если (!bError && ErrorText.IsEmpty())
714   Если (!DownloadLocalizationTargetOp.IsValid())
716     Записывает в bError значение true
719   Если ( !InRelativeOutputFilePathAndName.IsEmpty())
721     Если (!FPaths::FileExists(AbsoluteFilePathAndName))
723       Записывает в bError значение true
726   Иначе
728     Записывает в bError значение true
731   Если (bError)
733     Если (ErrorText.IsEmpty())
735       Записывает в ErrorText значение LOCTEXT("DownloadLatestFromLocalizationServiceFileProcessError", "An error occured when processing the file downloaded from the Localization Service.")
739 Иначе
741   Записывает в bError значение true
742   Если (ErrorText.IsEmpty())
744     Записывает в ErrorText значение LOCTEXT("DownloadLatestFromLocalizationServiceDownloadError", "An error occured while downloading the file from the Localization Service.")
748 Если (bError || !ErrorText.IsEmpty())
750   Если (ErrorText.IsEmpty())
752     Записывает в ErrorText значение LOCTEXT("DownloadLatestFromLocalizationServiceUnspecifiedError", "An unspecified error occured when trying download and import from the Localization Service.")
755   Объявляет — FText ErrorNotify = FText::Format(LOCTEXT("ImportLatestForAllCulturesForTargetFromOneSkyFail", "{0} translations for {1} target failed to import from OneSky!"), FText::FromString(InLocale), FText::FromString(TargetName));
756   Объявляет — FMessageLog OneSkyMessageLog("OneSky");
757   Вызывает OneSkyMessageLog.Error(ErrorNotify)
758   Вызывает OneSkyMessageLog.Error(ErrorText)
759   Вызывает OneSkyMessageLog.Notify(ErrorNotify)
762 Если (bFinishedDownloading)
764   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
765   Объявляет — const TSharedPtr<SWindow>& MainFrameParentWindow = MainFrameModule.GetParentWindow();
766   Если (bIsTargetSet)
768     Объявляет — ULocalizationTargetSet* TargetSet = Target->GetOuterULocalizationTargetSet();
769     Вызывает LocalizationCommandletTasks::ImportTextForTargets(MainFrameParentWindow.ToSharedRef(), TargetSet->TargetObjects, FPaths::GetPath(FPaths::GetPath(FPaths::GetPath(AbsoluteFilePathAndName))))
771   Иначе
773     Вызывает LocalizationCommandletTasks::ImportTextForTarget(MainFrameParentWindow.ToSharedRef(), Target, FPaths::GetPath(FPaths::GetPath(AbsoluteFilePathAndName)))
```

<a id="sym-152135"></a>

## FOneSkyLocalizationServiceProvider::ExportAllCulturesForTargetToOneSky

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 778 · function

```
void FOneSkyLocalizationServiceProvider::ExportAllCulturesForTargetToOneSky(TWeakObjectPtr<ULocalizationTarget> LocalizationTarget,bool bIsTargetSet)
```

AST · строки 778–827

```
780 Вызывает check(LocalizationTarget.IsValid())
783 Если (!bIsTargetSet)
785   Объявляет — bool bAccepted = GWarn->YesNof(FText::Format( LOCTEXT("ExportAllCulturesForTargetToOneSkyConfirm", "All data in OneSky for target {0} will be overwritten with your local copy!\nThis cannot be undone.\nAre you sure you want to export all cultures for this target to OneSky?"), FText::FromString(LocalizationTarget->Settings.Name)));
789   Если (!bAccepted)
791     Завершает вызов без значения
794   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
795   Объявляет — const TSharedPtr<SWindow>& MainFrameParentWindow = MainFrameModule.GetParentWindow();
796   Объявляет — FString EngineOrGamePath = LocalizationTarget->IsMemberOfEngineTargetSet() ? "Engine" : "Game";
797   Объявляет — FString AbsoluteFolderPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() / "Temp" / EngineOrGamePath / LocalizationTarget->Settings.Name);
800   Объявляет — IPlatformFile &PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
801   Вызывает PlatformFile.DeleteDirectoryRecursively(*AbsoluteFolderPath)
804   Вызывает LocalizationCommandletTasks::ExportTextForTarget(MainFrameParentWindow.ToSharedRef(), LocalizationTarget.Get(), AbsoluteFolderPath)
806   Вызывает GWarn->BeginSlowTask(LOCTEXT("ExportingToOneSky", "Exporting Latest to OneSky..."), true)
809 Перебор — for (FCultureStatistics CultureStats : LocalizationTarget->Settings.SupportedCulturesStatistics)
811   Объявляет — ILocalizationServiceProvider& Provider = ILocalizationServiceModule::Get().GetProvider();
812   Объявляет — TSharedRef<FUploadLocalizationTargetFile, ESPMode::ThreadSafe> UploadFileOp = ILocalizationServiceOperation::Create<FUploadLocalizationTargetFile>();
813   Вызывает UploadFileOp->SetInTargetGuid(LocalizationTarget->Settings.Guid)
814   Вызывает UploadFileOp->SetInLocale(CultureStats.CultureName)
815   Объявляет — FString EngineOrGamePath = LocalizationTarget->IsMemberOfEngineTargetSet() ? "Engine" : "Game";
818   Объявляет — FString Path = FPaths::ProjectSavedDir() / "Temp" / EngineOrGamePath / LocalizationTarget->Settings.Name / CultureStats.CultureName / LocalizationTarget->Settings.Name + ".po";
819   Вызывает FPaths::MakePathRelativeTo(Path, *FPaths::ProjectDir())
820   Вызывает UploadFileOp->SetInRelativeInputFilePathAndName(Path)
822   Вызывает FilesUploadingForExportToOneSky.Add(Path)
824   Вызывает Provider.Execute(UploadFileOp, TArray<FLocalizationServiceTranslationIdentifier>(), ELocalizationServiceOperationConcurrency::Asynchronous, FLocalizationServiceOperationComplete::CreateRaw(this, &FOneSkyLocalizationServiceProvider::ExportCultureForTargetToOneSky_Callback, bIsTargetSet))
```

<a id="sym-152136"></a>

## FOneSkyLocalizationServiceProvider::ExportCultureForTargetToOneSky_Callback

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 831 · function

```
void FOneSkyLocalizationServiceProvider::ExportCultureForTargetToOneSky_Callback(const FLocalizationServiceOperationRef & Operation,ELocalizationServiceOperationCommandResult::Type Result,bool bIsTargetSet)
```

AST · строки 831–912

```
833 Объявляет — TSharedPtr<FUploadLocalizationTargetFile, ESPMode::ThreadSafe> UploadLocalizationTargetOp = StaticCastSharedRef<FUploadLocalizationTargetFile>(Operation);
834 Объявляет — bool bError = !(Result == ELocalizationServiceOperationCommandResult::Succeeded);
835 Объявляет — FText ErrorText = FText::GetEmpty();
836 Объявляет — FGuid InTargetGuid;
837 Объявляет — FString InRelativeInputFilePathAndName;
838 Объявляет — FString TargetName = "";
839 Объявляет — FString CultureName = "";
840 Объявляет — ULocalizationTarget* Target = nullptr;
841 Если (UploadLocalizationTargetOp.IsValid())
843   Записывает в InTargetGuid значение UploadLocalizationTargetOp->GetInTargetGuid()
844   Записывает в CultureName значение UploadLocalizationTargetOp->GetInLocale()
845   Записывает в InRelativeInputFilePathAndName значение UploadLocalizationTargetOp->GetInRelativeInputFilePathAndName()
847   Записывает в TargetName значение FPaths::GetBaseFilename(InRelativeInputFilePathAndName)
848   Объявляет — FString EngineOrGamePath = FPaths::GetBaseFilename(FPaths::GetPath(FPaths::GetPath(FPaths::GetPath(InRelativeInputFilePathAndName))));
849   Объявляет — bool bIsEngineTarget = EngineOrGamePath == "Engine";
850   Записывает в Target значение ILocalizationModule::Get().GetLocalizationTargetByName(TargetName, bIsEngineTarget)
853   Вызывает FilesDownloadingForImportFromOneSky.Remove(InRelativeInputFilePathAndName)
855   Записывает в ErrorText значение UploadLocalizationTargetOp->GetOutErrorText()
857   Вызывает FilesUploadingForExportToOneSky.Remove(InRelativeInputFilePathAndName)
859   Объявляет — int32 TotalNumber = 0;
860   Если (bIsTargetSet)
862     Перебор — for (ULocalizationTarget* LocalizationTarget : Target->GetOuterULocalizationTargetSet()->TargetObjects)
864       Обновляет TotalNumber операцией += с LocalizationTarget->Settings.SupportedCulturesStatistics.Num()
867   Иначе
869     Записывает в TotalNumber значение Target->Settings.SupportedCulturesStatistics.Num()
873   Вызывает GWarn->StatusUpdate(TotalNumber - FilesUploadingForExportToOneSky.Num(), TotalNumber, LOCTEXT("UploadingFilestoLocalizationService", "Uploading Files to Localization Service..."))
877   Если (FilesUploadingForExportToOneSky.Num() == 0)
879     Вызывает GWarn->EndSlowTask()
884 Объявляет — FInternationalization& I18N = FInternationalization::Get();
885 Объявляет — FCulturePtr CulturePtr = I18N.GetCulture(CultureName);
886 Объявляет — FString CultureDisplayName = CultureName;
887 Если (CulturePtr.IsValid())
889   Записывает в CultureName значение CulturePtr->GetDisplayName()
892 Если (!bError && ErrorText.IsEmpty())
894   Объявляет — FText SuccessText = FText::Format(LOCTEXT("ExportTranslationsToTranslationServiceSuccess", "{0} translations for {1} target uploaded for processing to Translation Service."), FText::FromString(CultureDisplayName), FText::FromString(TargetName));
895   Объявляет — FMessageLog TranslationEditorMessageLog("TranslationEditor");
896   Вызывает TranslationEditorMessageLog.Info(SuccessText)
897   Вызывает TranslationEditorMessageLog.Notify(SuccessText, EMessageSeverity::Info, true)
899 Иначе
901   Если (ErrorText.IsEmpty())
903     Записывает в ErrorText значение LOCTEXT("ExportToLocalizationServiceUnspecifiedError", "An unspecified error occured when trying to export to the Localization Service.")
906   Объявляет — FText ErrorNotify = FText::Format(LOCTEXT("SaveSelectedTranslationsToTranslationServiceFail", "{0} translations for {1} target failed to export to Translation Service!"), FText::FromString(CultureDisplayName), FText::FromString(TargetName));
907   Объявляет — FMessageLog TranslationEditorMessageLog("TranslationEditor");
908   Вызывает TranslationEditorMessageLog.Error(ErrorNotify)
909   Вызывает TranslationEditorMessageLog.Error(ErrorText)
910   Вызывает TranslationEditorMessageLog.Notify(ErrorNotify)
```

<a id="sym-152137"></a>

## FOneSkyLocalizationServiceProvider::ImportAllTargetsForTargetSetFromOneSky

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 914 · function

```
void FOneSkyLocalizationServiceProvider::ImportAllTargetsForTargetSetFromOneSky(TWeakObjectPtr<ULocalizationTargetSet> LocalizationTargetSet)
```

AST · строки 914–925

```
916 Вызывает check(LocalizationTargetSet.IsValid())
918 Вызывает GWarn->BeginSlowTask(LOCTEXT("ImportingFromLocalizationService", "Importing Latest from Localization Service..."), true)
920 Объявляет — bool bIsTargetSet = true;
921 Перебор — for (ULocalizationTarget* LocalizationTarget : LocalizationTargetSet->TargetObjects)
923   Вызывает ImportAllCulturesForTargetFromOneSky(LocalizationTarget, bIsTargetSet)
```

<a id="sym-152138"></a>

## FOneSkyLocalizationServiceProvider::ExportAllTargetsForTargetSetToOneSky

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.cpp, строка 927 · function

```
void FOneSkyLocalizationServiceProvider::ExportAllTargetsForTargetSetToOneSky(TWeakObjectPtr<ULocalizationTargetSet> LocalizationTargetSet)
```

AST · строки 927–969

```
931 Если (!LocalizationTargetSet.IsValid())
933   Завершает вызов без значения
936 Если (LocalizationTargetSet->TargetObjects.Num() < 1)
938   Завершает вызов без значения
941 Объявляет — FString EngineOrGamePath = LocalizationTargetSet->TargetObjects[0]->IsMemberOfEngineTargetSet() ? "Engine" : "Game";
943 Объявляет — bool bAccepted = GWarn->YesNof( FText::Format(LOCTEXT("ExportAllCulturesForTargetsToOneSkyConfirm", "All data in OneSky for the {0} set of Targets will be overwritten with your local copy!\nThis cannot be undone.\nAre you sure you want to export all cultures for all targets for this set of targets to OneSky?"), FText::FromString(EngineOrGamePath)));
947 Если (!bAccepted)
949   Завершает вызов без значения
952 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
953 Объявляет — const TSharedPtr<SWindow>& MainFrameParentWindow = MainFrameModule.GetParentWindow();
954 Объявляет — FString AbsoluteFolderPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() / "Temp" / EngineOrGamePath / "");
956 Объявляет — IPlatformFile &PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
958 Вызывает PlatformFile.DeleteDirectoryRecursively(*AbsoluteFolderPath)
960 Вызывает LocalizationCommandletTasks::ExportTextForTargets(MainFrameParentWindow.ToSharedRef(), LocalizationTargetSet->TargetObjects, AbsoluteFolderPath)
962 Вызывает GWarn->BeginSlowTask(LOCTEXT("ExportingToOneSky", "Exporting Latest to OneSky..."), true)
964 Объявляет — bool bIsTargetSet = true;
965 Перебор — for (ULocalizationTarget* LocalizationTarget : LocalizationTargetSet->TargetObjects)
967   Вызывает ExportAllCulturesForTargetToOneSky(LocalizationTarget, bIsTargetSet)
```

<a id="sym-152139"></a>

## FLocalizationServiceTranslationIdentifierKeyFuncs::GetSetKey

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 32 · function

```
KeyInitType FLocalizationServiceTranslationIdentifierKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 32–35

```
34 Возвращает Element.Key
```

<a id="sym-152140"></a>

## FLocalizationServiceTranslationIdentifierKeyFuncs::Matches

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 36 · function

```
bool FLocalizationServiceTranslationIdentifierKeyFuncs::Matches(const FLocalizationServiceTranslationIdentifier & A,const FLocalizationServiceTranslationIdentifier & B)
```

AST · строки 36–43

```
38 Возвращает A.Culture.IsValid() && B.Culture.IsValid() && A.LocalizationTargetGuid == B.LocalizationTargetGuid && A.Culture->GetName().Equals(B.Culture->GetName()) && A.Namespace.Equals(B.Namespace, ESearchCase::CaseSensitive) && A.Source.Equals(B.Source, ESearchCase::CaseSensitive)
```

<a id="sym-152141"></a>

## FLocalizationServiceTranslationIdentifierKeyFuncs::GetKeyHash

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 44 · function

```
uint32 FLocalizationServiceTranslationIdentifierKeyFuncs::GetKeyHash(const FLocalizationServiceTranslationIdentifier & Key)
```

AST · строки 44–57

```
46 Если (!Key.Culture.IsValid())
48   Возвращает 0
51 Объявляет — uint32 GuidHash = GetTypeHash(Key.LocalizationTargetGuid);
52 Объявляет — uint32 CultureHash = FCrc::StrCrc32<TCHAR>(*Key.Culture->GetName());
53 Объявляет — uint32 NamespaceHash = FCrc::StrCrc32<TCHAR>(*Key.Namespace);
54 Объявляет — uint32 SourceHash = FCrc::StrCrc32<TCHAR>(*Key.Source);
56 Возвращает HashCombine(HashCombine(HashCombine(GuidHash, CultureHash), NamespaceHash), SourceHash)
```

<a id="sym-152142"></a>

## FOneSkyLocalizationServiceProvider::FOneSkyLocalizationServiceProvider

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 73 · function

```
FOneSkyLocalizationServiceProvider::FOneSkyLocalizationServiceProvider()
```

AST · строки 73–77

```
74 Инициализирует — : bServerAvailable(false) , PersistentConnection(NULL)
76 Пустое тело функции.
```

<a id="sym-152143"></a>

## FOneSkyLocalizationServiceProvider::Init

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 80 · prototype

```
void FOneSkyLocalizationServiceProvider::Init(bool bForceConnection=true)
```

[Разбор связанной реализации](symbols-0153.md#sym-152101)

Комментарий исходника

```
ILocalizationServiceProvider implementation
```

<a id="sym-152144"></a>

## FOneSkyLocalizationServiceProvider::Close

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 81 · prototype

```
void FOneSkyLocalizationServiceProvider::Close()
```

[Разбор связанной реализации](symbols-0153.md#sym-152102)

<a id="sym-152145"></a>

## FOneSkyLocalizationServiceProvider::GetStatusText

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 82 · prototype

```
FText FOneSkyLocalizationServiceProvider::GetStatusText() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152104)

<a id="sym-152146"></a>

## FOneSkyLocalizationServiceProvider::IsEnabled

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 83 · prototype

```
bool FOneSkyLocalizationServiceProvider::IsEnabled() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152105)

<a id="sym-152147"></a>

## FOneSkyLocalizationServiceProvider::IsAvailable

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 84 · prototype

```
bool FOneSkyLocalizationServiceProvider::IsAvailable() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152106)

<a id="sym-152148"></a>

## FOneSkyLocalizationServiceProvider::GetName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 85 · prototype

```
const FName & FOneSkyLocalizationServiceProvider::GetName(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-152149"></a>

## FOneSkyLocalizationServiceProvider::GetDisplayName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 86 · prototype

```
const FText FOneSkyLocalizationServiceProvider::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152109)

<a id="sym-152150"></a>

## FOneSkyLocalizationServiceProvider::GetState

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 87 · prototype

```
ELocalizationServiceOperationCommandResult::Type FOneSkyLocalizationServiceProvider::GetState(const TArray<FLocalizationServiceTranslationIdentifier> & InTranslationIds,TArray<TSharedRef<ILocalizationServiceState,ESPMode::ThreadSafe>> & OutState,ELocalizationServiceCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0153.md#sym-152110)

<a id="sym-152151"></a>

## FOneSkyLocalizationServiceProvider::Execute

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 88 · prototype

```
ELocalizationServiceOperationCommandResult::Type FOneSkyLocalizationServiceProvider::Execute(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation,const TArray<FLocalizationServiceTranslationIdentifier> & InTranslationIds,ELocalizationServiceOperationConcurrency::Type InConcurrency=ELocalizationServiceOperationConcurrency::Synchronous,const FLocalizationServiceOperationComplete & InOperationCompleteDelegate=FLocalizationServiceOperationComplete ())
```

[Разбор связанной реализации](symbols-0153.md#sym-152111)

<a id="sym-152152"></a>

## FOneSkyLocalizationServiceProvider::CanCancelOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 89 · prototype

```
bool FOneSkyLocalizationServiceProvider::CanCancelOperation(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152112)

<a id="sym-152153"></a>

## FOneSkyLocalizationServiceProvider::CancelOperation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 90 · prototype

```
void FOneSkyLocalizationServiceProvider::CancelOperation(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation)
```

[Разбор связанной реализации](symbols-0153.md#sym-152113)

<a id="sym-152154"></a>

## FOneSkyLocalizationServiceProvider::Tick

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 91 · prototype

```
void FOneSkyLocalizationServiceProvider::Tick()
```

[Разбор связанной реализации](symbols-0153.md#sym-152115)

<a id="sym-152155"></a>

## FOneSkyLocalizationServiceProvider::CustomizeSettingsDetails

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 93 · prototype

```
void FOneSkyLocalizationServiceProvider::CustomizeSettingsDetails(IDetailCategoryBuilder & DetailCategoryBuilder) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152119)

<a id="sym-152156"></a>

## FOneSkyLocalizationServiceProvider::CustomizeTargetDetails

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 94 · prototype

```
void FOneSkyLocalizationServiceProvider::CustomizeTargetDetails(IDetailCategoryBuilder & DetailCategoryBuilder,TWeakObjectPtr<ULocalizationTarget> LocalizationTarget) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152122)

<a id="sym-152157"></a>

## FOneSkyLocalizationServiceProvider::CustomizeTargetToolbar

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 95 · prototype

```
void FOneSkyLocalizationServiceProvider::CustomizeTargetToolbar(TSharedRef<FExtender> & MenuExtender,TWeakObjectPtr<ULocalizationTarget> LocalizationTarget) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152124)

<a id="sym-152158"></a>

## FOneSkyLocalizationServiceProvider::CustomizeTargetSetToolbar

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 96 · prototype

```
void FOneSkyLocalizationServiceProvider::CustomizeTargetSetToolbar(TSharedRef<FExtender> & MenuExtender,TWeakObjectPtr<ULocalizationTargetSet> ULocalizationTargetSet) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152126)

<a id="sym-152159"></a>

## FOneSkyLocalizationServiceProvider::RegisterWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 103 · prototype

```
void FOneSkyLocalizationServiceProvider::RegisterWorker(const FName & InName,const FGetOneSkyLocalizationServiceWorker & InDelegate)
```

[Разбор связанной реализации](symbols-0153.md#sym-152129)

Комментарий исходника

```
Register a worker with the provider.
This is used internally so the provider can maintain a map of all available operations.
```

<a id="sym-152160"></a>

## FOneSkyLocalizationServiceProvider::GetStateInternal

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 106 · prototype

```
TSharedRef<FOneSkyLocalizationServiceState,ESPMode::ThreadSafe> FOneSkyLocalizationServiceProvider::GetStateInternal(const FLocalizationServiceTranslationIdentifier & InTranslationId)
```

[Разбор связанной реализации](symbols-0153.md#sym-152103)

Комментарий исходника

```
Helper function used to update state cache
```

<a id="sym-152161"></a>

## FOneSkyLocalizationServiceProvider::EstablishPersistentConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 113 · prototype

```
bool FOneSkyLocalizationServiceProvider::EstablishPersistentConnection()
```

[Разбор связанной реализации](symbols-0153.md#sym-152107)

Комментарий исходника

```
Connects to the Localization service server if the persistent connection is not already established.

@return true if the connection is established or became established and false if the connection failed.
```

<a id="sym-152162"></a>

## FOneSkyLocalizationServiceProvider::GetPersistentConnection

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 116 · function

```
class:FOneSkyConnection * FOneSkyLocalizationServiceProvider::GetPersistentConnection()
```

AST · строки 116–119

```
118 Возвращает PersistentConnection
```

<a id="sym-152163"></a>

## FOneSkyLocalizationServiceProvider::EnqueShowImportTask

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 122 · function

```
void FOneSkyLocalizationServiceProvider::EnqueShowImportTask(FShowImportTaskQueueItem QueueItem)
```

Передаёт управление ShowImportTaskQueue.Enqueue с аргументами QueueItem. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает ShowImportTaskQueue.Enqueue(QueueItem)
```

<a id="sym-152164"></a>

## FOneSkyLocalizationServiceProvider::CreateWorker

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 130 · prototype

```
TSharedPtr<class IOneSkyLocalizationServiceWorker,ESPMode::ThreadSafe> FOneSkyLocalizationServiceProvider::CreateWorker(const FName & InOperationName) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152128)

Комментарий исходника

```
Helper function used to create a worker for a particular operation
```

<a id="sym-152165"></a>

## FOneSkyLocalizationServiceProvider::OutputCommandMessages

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 135 · prototype

```
void FOneSkyLocalizationServiceProvider::OutputCommandMessages(const class FOneSkyLocalizationServiceCommand & InCommand) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152114)

Комментарий исходника

```
Logs any messages that a command needs to output.
```

<a id="sym-152166"></a>

## FOneSkyLocalizationServiceProvider::ExecuteSynchronousCommand

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 142 · prototype

```
ELocalizationServiceOperationCommandResult::Type FOneSkyLocalizationServiceProvider::ExecuteSynchronousCommand(class FOneSkyLocalizationServiceCommand & InCommand,const FText & Task,bool bSuppressResponseMsg)
```

[Разбор связанной реализации](symbols-0153.md#sym-152130)

Комментарий исходника

```
Helper function for running command 'synchronously'.
This really doesn't execute synchronously; rather it adds the command to the queue & does not return until
the command is completed.
```

<a id="sym-152167"></a>

## FOneSkyLocalizationServiceProvider::IssueCommand

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 147 · prototype

```
ELocalizationServiceOperationCommandResult::Type FOneSkyLocalizationServiceProvider::IssueCommand(class FOneSkyLocalizationServiceCommand & InCommand,const bool bSynchronous)
```

[Разбор связанной реализации](symbols-0153.md#sym-152132)

Комментарий исходника

```
Run a command synchronously or asynchronously.
```

<a id="sym-152168"></a>

## FOneSkyLocalizationServiceProvider::AddTargetToolbarButtons

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 150 · prototype

```
void FOneSkyLocalizationServiceProvider::AddTargetToolbarButtons(FToolBarBuilder & ToolbarBuilder,TWeakObjectPtr<ULocalizationTarget> InLocalizationTarget,TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0153.md#sym-152125)

Комментарий исходника

```
Add the buttons to the toolbar for this localization target
```

<a id="sym-152169"></a>

## FOneSkyLocalizationServiceProvider::AddTargetSetToolbarButtons

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 153 · prototype

```
void FOneSkyLocalizationServiceProvider::AddTargetSetToolbarButtons(FToolBarBuilder & ToolbarBuilder,TWeakObjectPtr<ULocalizationTargetSet> InLocalizationTargetSet,TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0153.md#sym-152127)

Комментарий исходника

```
Add the buttons to the toolbar for this set of localization targets
```

<a id="sym-152170"></a>

## FOneSkyLocalizationServiceProvider::ImportAllCulturesForTargetFromOneSky

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 156 · prototype

```
void FOneSkyLocalizationServiceProvider::ImportAllCulturesForTargetFromOneSky(TWeakObjectPtr<ULocalizationTarget> LocalizationTarget,bool bIsTargetSet)
```

[Разбор связанной реализации](symbols-0153.md#sym-152133)

Комментарий исходника

```
Download and import all translations for all cultures for the specified target from OneSky
```

<a id="sym-152171"></a>

## FOneSkyLocalizationServiceProvider::ImportCultureForTargetFromOneSky_Callback

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 159 · prototype

```
void FOneSkyLocalizationServiceProvider::ImportCultureForTargetFromOneSky_Callback(const FLocalizationServiceOperationRef & Operation,ELocalizationServiceOperationCommandResult::Type Result,bool yes)
```

[Разбор связанной реализации](symbols-0153.md#sym-152134)

Комментарий исходника

```
Called when done downloading localization data for culture for a target from OneSky
```

<a id="sym-152172"></a>

## FOneSkyLocalizationServiceProvider::ExportAllCulturesForTargetToOneSky

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 162 · prototype

```
void FOneSkyLocalizationServiceProvider::ExportAllCulturesForTargetToOneSky(TWeakObjectPtr<ULocalizationTarget> LocalizationTarget,bool bIsTargetSet)
```

[Разбор связанной реализации](symbols-0153.md#sym-152135)

Комментарий исходника

```
Export and upload all cultures for a localization target to OneSky
```

<a id="sym-152173"></a>

## FOneSkyLocalizationServiceProvider::ExportCultureForTargetToOneSky_Callback

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 165 · prototype

```
void FOneSkyLocalizationServiceProvider::ExportCultureForTargetToOneSky_Callback(const FLocalizationServiceOperationRef & Operation,ELocalizationServiceOperationCommandResult::Type Result,bool bIsTargetSet)
```

[Разбор связанной реализации](symbols-0153.md#sym-152136)

Комментарий исходника

```
Called when done uploading localization data for a culture for a target from OnSky
```

<a id="sym-152174"></a>

## FOneSkyLocalizationServiceProvider::ImportAllTargetsForTargetSetFromOneSky

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 168 · prototype

```
void FOneSkyLocalizationServiceProvider::ImportAllTargetsForTargetSetFromOneSky(TWeakObjectPtr<ULocalizationTargetSet> LocalizationTargetSet)
```

[Разбор связанной реализации](symbols-0153.md#sym-152137)

Комментарий исходника

```
Download and import all translations for all cultures for all targets for the specified target set from OneSky
```

<a id="sym-152175"></a>

## FOneSkyLocalizationServiceProvider::ExportAllTargetsForTargetSetToOneSky

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceProvider.h, строка 171 · prototype

```
void FOneSkyLocalizationServiceProvider::ExportAllTargetsForTargetSetToOneSky(TWeakObjectPtr<ULocalizationTargetSet> LocalizationTargetSet)
```

[Разбор связанной реализации](symbols-0153.md#sym-152138)

Комментарий исходника

```
Export and upload all cultures for all targets for a localization target set to OneSky
```

<a id="sym-152176"></a>

## FOneSkyListProjectGroupsResponseMeta::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 13 · prototype

```
FOneSkyListProjectGroupsResponseMeta::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152177"></a>

## FOneSkyListProjectGroupsResponseMeta::FOneSkyListProjectGroupsResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 37 · function

```
FOneSkyListProjectGroupsResponseMeta::FOneSkyListProjectGroupsResponseMeta()
```

AST · строки 37–45

```
38 Инициализирует — : status(-1) , record_count(-1) , page_count(-1) , next_page(TEXT("")) , prev_page(TEXT("")) , first_page(TEXT("")) , last_page(TEXT(""))
45 Пустое тело функции.
```

<a id="sym-152178"></a>

## FOneSkyListProjectGroupsResponseMeta::FOneSkyListProjectGroupsResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 48 · function

```
FOneSkyListProjectGroupsResponseMeta::FOneSkyListProjectGroupsResponseMeta(ENoInit)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-152179"></a>

## FOneSkyListProjectGroupsResponseDataItem::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 55 · prototype

```
FOneSkyListProjectGroupsResponseDataItem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152180"></a>

## FOneSkyListProjectGroupsResponseDataItem::FOneSkyListProjectGroupsResponseDataItem

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 64 · function

```
FOneSkyListProjectGroupsResponseDataItem::FOneSkyListProjectGroupsResponseDataItem()
```

AST · строки 64–67

```
65 Инициализирует — : id("-1") , name(TEXT(""))
67 Пустое тело функции.
```

<a id="sym-152181"></a>

## FOneSkyListProjectGroupsResponseDataItem::FOneSkyListProjectGroupsResponseDataItem

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 70 · function

```
FOneSkyListProjectGroupsResponseDataItem::FOneSkyListProjectGroupsResponseDataItem(ENoInit)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-152182"></a>

## FOneSkyListProjectGroupsResponse::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 80 · prototype

```
FOneSkyListProjectGroupsResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152183"></a>

## FOneSkyListProjectGroupsResponse::FOneSkyListProjectGroupsResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 89 · function

```
FOneSkyListProjectGroupsResponse::FOneSkyListProjectGroupsResponse()
```

AST · строки 89–92

```
90 Инициализирует — : meta() , data()
92 Пустое тело функции.
```

<a id="sym-152184"></a>

## FOneSkyListProjectGroupsResponse::FOneSkyListProjectGroupsResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 95 · function

```
FOneSkyListProjectGroupsResponse::FOneSkyListProjectGroupsResponse(ENoInit)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-152185"></a>

## FOneSkyShowProjectGroupResponseMeta::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 106 · prototype

```
FOneSkyShowProjectGroupResponseMeta::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152186"></a>

## FOneSkyShowProjectGroupResponseMeta::FOneSkyShowProjectGroupResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 112 · function

```
FOneSkyShowProjectGroupResponseMeta::FOneSkyShowProjectGroupResponseMeta()
```

AST · строки 112–114

```
113 Инициализирует — : status(-1)
114 Пустое тело функции.
```

<a id="sym-152187"></a>

## FOneSkyShowProjectGroupResponseMeta::FOneSkyShowProjectGroupResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 117 · function

```
FOneSkyShowProjectGroupResponseMeta::FOneSkyShowProjectGroupResponseMeta(ENoInit)
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-152188"></a>

## FOneSkyShowProjectGroupResponseData::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 123 · prototype

```
FOneSkyShowProjectGroupResponseData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152189"></a>

## FOneSkyShowProjectGroupResponseData::FOneSkyShowProjectGroupResponseData

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 138 · function

```
FOneSkyShowProjectGroupResponseData::FOneSkyShowProjectGroupResponseData()
```

AST · строки 138–143

```
139 Инициализирует — : id("-1") , name(TEXT("")) , description(-1) , project_count("-1")
143 Пустое тело функции.
```

<a id="sym-152190"></a>

## FOneSkyShowProjectGroupResponseData::FOneSkyShowProjectGroupResponseData

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 146 · function

```
FOneSkyShowProjectGroupResponseData::FOneSkyShowProjectGroupResponseData(ENoInit)
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-152191"></a>

## FOneSkyShowProjectGroupResponse::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 156 · prototype

```
FOneSkyShowProjectGroupResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152192"></a>

## FOneSkyShowProjectGroupResponse::FOneSkyShowProjectGroupResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 165 · function

```
FOneSkyShowProjectGroupResponse::FOneSkyShowProjectGroupResponse()
```

AST · строки 165–168

```
166 Инициализирует — : meta() , data()
168 Пустое тело функции.
```

<a id="sym-152193"></a>

## FOneSkyShowProjectGroupResponse::FOneSkyShowProjectGroupResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 171 · function

```
FOneSkyShowProjectGroupResponse::FOneSkyShowProjectGroupResponse(ENoInit)
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-152194"></a>

## FOneSkyCreateProjectGroupResponseMeta::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 182 · prototype

```
FOneSkyCreateProjectGroupResponseMeta::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152195"></a>

## FOneSkyCreateProjectGroupResponseMeta::FOneSkyCreateProjectGroupResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 188 · function

```
FOneSkyCreateProjectGroupResponseMeta::FOneSkyCreateProjectGroupResponseMeta()
```

AST · строки 188–190

```
189 Инициализирует — : status(-1)
190 Пустое тело функции.
```

<a id="sym-152196"></a>

## FOneSkyCreateProjectGroupResponseMeta::FOneSkyCreateProjectGroupResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 193 · function

```
FOneSkyCreateProjectGroupResponseMeta::FOneSkyCreateProjectGroupResponseMeta(ENoInit)
```

AST · строки 193–193

```
193 Пустое тело функции.
```

<a id="sym-152197"></a>

## FOneSkyCreateProjectGroupResponseBaseLanguage::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 199 · prototype

```
FOneSkyCreateProjectGroupResponseBaseLanguage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152198"></a>

## FOneSkyCreateProjectGroupResponseBaseLanguage::FOneSkyCreateProjectGroupResponseBaseLanguage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 217 · function

```
FOneSkyCreateProjectGroupResponseBaseLanguage::FOneSkyCreateProjectGroupResponseBaseLanguage()
```

AST · строки 217–223

```
218 Инициализирует — : code("") , english_name("") , local_name("") , locale("") , region("")
223 Пустое тело функции.
```

<a id="sym-152199"></a>

## FOneSkyCreateProjectGroupResponseBaseLanguage::FOneSkyCreateProjectGroupResponseBaseLanguage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 226 · function

```
FOneSkyCreateProjectGroupResponseBaseLanguage::FOneSkyCreateProjectGroupResponseBaseLanguage(ENoInit)
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-152200"></a>

## FOneSkyCreateProjectGroupResponseData::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 232 · prototype

```
FOneSkyCreateProjectGroupResponseData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152201"></a>

## FOneSkyCreateProjectGroupResponseData::FOneSkyCreateProjectGroupResponseData

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 244 · function

```
FOneSkyCreateProjectGroupResponseData::FOneSkyCreateProjectGroupResponseData()
```

AST · строки 244–248

```
245 Инициализирует — : id(-1) , name(TEXT("")) , base_language()
248 Пустое тело функции.
```

<a id="sym-152202"></a>

## FOneSkyCreateProjectGroupResponseData::FOneSkyCreateProjectGroupResponseData

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 251 · function

```
FOneSkyCreateProjectGroupResponseData::FOneSkyCreateProjectGroupResponseData(ENoInit)
```

AST · строки 251–251

```
251 Пустое тело функции.
```

<a id="sym-152203"></a>

## FOneSkyCreateProjectGroupResponse::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 261 · prototype

```
FOneSkyCreateProjectGroupResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152204"></a>

## FOneSkyCreateProjectGroupResponse::FOneSkyCreateProjectGroupResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 270 · function

```
FOneSkyCreateProjectGroupResponse::FOneSkyCreateProjectGroupResponse()
```

AST · строки 270–273

```
271 Инициализирует — : meta() , data()
273 Пустое тело функции.
```

<a id="sym-152205"></a>

## FOneSkyCreateProjectGroupResponse::FOneSkyCreateProjectGroupResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 276 · function

```
FOneSkyCreateProjectGroupResponse::FOneSkyCreateProjectGroupResponse(ENoInit)
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-152206"></a>

## FOneSkyListProjectGroupLanguagesResponseMeta::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 287 · prototype

```
FOneSkyListProjectGroupLanguagesResponseMeta::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152207"></a>

## FOneSkyListProjectGroupLanguagesResponseMeta::FOneSkyListProjectGroupLanguagesResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 296 · function

```
FOneSkyListProjectGroupLanguagesResponseMeta::FOneSkyListProjectGroupLanguagesResponseMeta()
```

AST · строки 296–299

```
297 Инициализирует — : status(-1) , record_count(-1)
299 Пустое тело функции.
```

<a id="sym-152208"></a>

## FOneSkyListProjectGroupLanguagesResponseMeta::FOneSkyListProjectGroupLanguagesResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 302 · function

```
FOneSkyListProjectGroupLanguagesResponseMeta::FOneSkyListProjectGroupLanguagesResponseMeta(ENoInit)
```

AST · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-152209"></a>

## FOneSkyListProjectGroupLanguagesResponseDataItem::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 308 · prototype

```
FOneSkyListProjectGroupLanguagesResponseDataItem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152210"></a>

## FOneSkyListProjectGroupLanguagesResponseDataItem::FOneSkyListProjectGroupLanguagesResponseDataItem

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 329 · function

```
FOneSkyListProjectGroupLanguagesResponseDataItem::FOneSkyListProjectGroupLanguagesResponseDataItem()
```

AST · строки 329–336

```
330 Инициализирует — : code("") , english_name("") , local_name("") , locale("") , region("") , is_base_language(false)
336 Пустое тело функции.
```

<a id="sym-152211"></a>

## FOneSkyListProjectGroupLanguagesResponseDataItem::FOneSkyListProjectGroupLanguagesResponseDataItem

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 339 · function

```
FOneSkyListProjectGroupLanguagesResponseDataItem::FOneSkyListProjectGroupLanguagesResponseDataItem(ENoInit)
```

AST · строки 339–339

```
339 Пустое тело функции.
```

<a id="sym-152212"></a>

## FOneSkyListProjectGroupLanguagesResponse::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 349 · prototype

```
FOneSkyListProjectGroupLanguagesResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152213"></a>

## FOneSkyListProjectGroupLanguagesResponse::FOneSkyListProjectGroupLanguagesResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 358 · function

```
FOneSkyListProjectGroupLanguagesResponse::FOneSkyListProjectGroupLanguagesResponse()
```

AST · строки 358–361

```
359 Инициализирует — : meta() , data()
361 Пустое тело функции.
```

<a id="sym-152214"></a>

## FOneSkyListProjectGroupLanguagesResponse::FOneSkyListProjectGroupLanguagesResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 364 · function

```
FOneSkyListProjectGroupLanguagesResponse::FOneSkyListProjectGroupLanguagesResponse(ENoInit)
```

AST · строки 364–364

```
364 Пустое тело функции.
```

<a id="sym-152215"></a>

## FOneSkyListProjectsInGroupResponseMeta::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 375 · prototype

```
FOneSkyListProjectsInGroupResponseMeta::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152216"></a>

## FOneSkyListProjectsInGroupResponseMeta::FOneSkyListProjectsInGroupResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 384 · function

```
FOneSkyListProjectsInGroupResponseMeta::FOneSkyListProjectsInGroupResponseMeta()
```

AST · строки 384–387

```
385 Инициализирует — : status(-1) , record_count(-1)
387 Пустое тело функции.
```

<a id="sym-152217"></a>

## FOneSkyListProjectsInGroupResponseMeta::FOneSkyListProjectsInGroupResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 390 · function

```
FOneSkyListProjectsInGroupResponseMeta::FOneSkyListProjectsInGroupResponseMeta(ENoInit)
```

AST · строки 390–390

```
390 Пустое тело функции.
```

<a id="sym-152218"></a>

## FOneSkyListProjectsInGroupResponseDataItem::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 396 · prototype

```
FOneSkyListProjectsInGroupResponseDataItem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152219"></a>

## FOneSkyListProjectsInGroupResponseDataItem::FOneSkyListProjectsInGroupResponseDataItem

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 405 · function

```
FOneSkyListProjectsInGroupResponseDataItem::FOneSkyListProjectsInGroupResponseDataItem()
```

AST · строки 405–408

```
406 Инициализирует — : id(-1) , name(TEXT(""))
408 Пустое тело функции.
```

<a id="sym-152220"></a>

## FOneSkyListProjectsInGroupResponseDataItem::FOneSkyListProjectsInGroupResponseDataItem

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 411 · function

```
FOneSkyListProjectsInGroupResponseDataItem::FOneSkyListProjectsInGroupResponseDataItem(ENoInit)
```

AST · строки 411–411

```
411 Пустое тело функции.
```

<a id="sym-152221"></a>

## FOneSkyListProjectsInGroupResponse::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 421 · prototype

```
FOneSkyListProjectsInGroupResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152222"></a>

## FOneSkyListProjectsInGroupResponse::FOneSkyListProjectsInGroupResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 430 · function

```
FOneSkyListProjectsInGroupResponse::FOneSkyListProjectsInGroupResponse()
```

AST · строки 430–433

```
431 Инициализирует — : meta() , data()
433 Пустое тело функции.
```

<a id="sym-152223"></a>

## FOneSkyListProjectsInGroupResponse::FOneSkyListProjectsInGroupResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 436 · function

```
FOneSkyListProjectsInGroupResponse::FOneSkyListProjectsInGroupResponse(ENoInit)
```

AST · строки 436–436

```
436 Пустое тело функции.
```

<a id="sym-152224"></a>

## FOneSkyShowProjectResponseMeta::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 447 · prototype

```
FOneSkyShowProjectResponseMeta::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152225"></a>

## FOneSkyShowProjectResponseMeta::FOneSkyShowProjectResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 453 · function

```
FOneSkyShowProjectResponseMeta::FOneSkyShowProjectResponseMeta()
```

AST · строки 453–455

```
454 Инициализирует — : status(-1)
455 Пустое тело функции.
```

<a id="sym-152226"></a>

## FOneSkyShowProjectResponseMeta::FOneSkyShowProjectResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 458 · function

```
FOneSkyShowProjectResponseMeta::FOneSkyShowProjectResponseMeta(ENoInit)
```

AST · строки 458–458

```
458 Пустое тело функции.
```

<a id="sym-152227"></a>

## FOneSkyShowProjectResponseProjectType::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 465 · prototype

```
FOneSkyShowProjectResponseProjectType::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152228"></a>

## FOneSkyShowProjectResponseProjectType::FOneSkyShowProjectResponseProjectType

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 474 · function

```
FOneSkyShowProjectResponseProjectType::FOneSkyShowProjectResponseProjectType()
```

AST · строки 474–477

```
475 Инициализирует — : code("") , name("")
477 Пустое тело функции.
```

<a id="sym-152229"></a>

## FOneSkyShowProjectResponseProjectType::FOneSkyShowProjectResponseProjectType

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 480 · function

```
FOneSkyShowProjectResponseProjectType::FOneSkyShowProjectResponseProjectType(ENoInit)
```

AST · строки 480–480

```
480 Пустое тело функции.
```

<a id="sym-152230"></a>

## FOneSkyShowProjectResponseData::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 486 · prototype

```
FOneSkyShowProjectResponseData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152231"></a>

## FOneSkyShowProjectResponseData::FOneSkyShowProjectResponseData

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 507 · function

```
FOneSkyShowProjectResponseData::FOneSkyShowProjectResponseData()
```

AST · строки 507–513

```
508 Инициализирует — : id(-1) , name(TEXT("")) , description("") , string_count(-1) , word_count(-1)
513 Пустое тело функции.
```

<a id="sym-152232"></a>

## FOneSkyShowProjectResponseData::FOneSkyShowProjectResponseData

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 516 · function

```
FOneSkyShowProjectResponseData::FOneSkyShowProjectResponseData(ENoInit)
```

AST · строки 516–516

```
516 Пустое тело функции.
```

<a id="sym-152233"></a>

## FOneSkyShowProjectResponse::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 526 · prototype

```
FOneSkyShowProjectResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152234"></a>

## FOneSkyShowProjectResponse::FOneSkyShowProjectResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 535 · function

```
FOneSkyShowProjectResponse::FOneSkyShowProjectResponse()
```

AST · строки 535–538

```
536 Инициализирует — : meta() , data()
538 Пустое тело функции.
```

<a id="sym-152235"></a>

## FOneSkyShowProjectResponse::FOneSkyShowProjectResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 541 · function

```
FOneSkyShowProjectResponse::FOneSkyShowProjectResponse(ENoInit)
```

AST · строки 541–541

```
541 Пустое тело функции.
```

<a id="sym-152236"></a>

## FOneSkyCreateProjectResponseMeta::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 552 · prototype

```
FOneSkyCreateProjectResponseMeta::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152237"></a>

## FOneSkyCreateProjectResponseMeta::FOneSkyCreateProjectResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 558 · function

```
FOneSkyCreateProjectResponseMeta::FOneSkyCreateProjectResponseMeta()
```

AST · строки 558–560

```
559 Инициализирует — : status(-1)
560 Пустое тело функции.
```

<a id="sym-152238"></a>

## FOneSkyCreateProjectResponseMeta::FOneSkyCreateProjectResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 563 · function

```
FOneSkyCreateProjectResponseMeta::FOneSkyCreateProjectResponseMeta(ENoInit)
```

AST · строки 563–563

```
563 Пустое тело функции.
```

<a id="sym-152239"></a>

## FOneSkyCreateProjectResponseProjectType::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 570 · prototype

```
FOneSkyCreateProjectResponseProjectType::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152240"></a>

## FOneSkyCreateProjectResponseProjectType::FOneSkyCreateProjectResponseProjectType

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 579 · function

```
FOneSkyCreateProjectResponseProjectType::FOneSkyCreateProjectResponseProjectType()
```

AST · строки 579–582

```
580 Инициализирует — : code("") , name("")
582 Пустое тело функции.
```

<a id="sym-152241"></a>

## FOneSkyCreateProjectResponseProjectType::FOneSkyCreateProjectResponseProjectType

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 585 · function

```
FOneSkyCreateProjectResponseProjectType::FOneSkyCreateProjectResponseProjectType(ENoInit)
```

AST · строки 585–585

```
585 Пустое тело функции.
```

<a id="sym-152242"></a>

## FOneSkyCreateProjectResponseData::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 591 · prototype

```
FOneSkyCreateProjectResponseData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152243"></a>

## FOneSkyCreateProjectResponseData::FOneSkyCreateProjectResponseData

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 606 · function

```
FOneSkyCreateProjectResponseData::FOneSkyCreateProjectResponseData()
```

AST · строки 606–610

```
607 Инициализирует — : id(-1) , name(TEXT("")) , description("")
610 Пустое тело функции.
```

<a id="sym-152244"></a>

## FOneSkyCreateProjectResponseData::FOneSkyCreateProjectResponseData

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 613 · function

```
FOneSkyCreateProjectResponseData::FOneSkyCreateProjectResponseData(ENoInit)
```

AST · строки 613–613

```
613 Пустое тело функции.
```

<a id="sym-152245"></a>

## FOneSkyCreateProjectResponse::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 623 · prototype

```
FOneSkyCreateProjectResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152246"></a>

## FOneSkyCreateProjectResponse::FOneSkyCreateProjectResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 632 · function

```
FOneSkyCreateProjectResponse::FOneSkyCreateProjectResponse()
```

AST · строки 632–635

```
633 Инициализирует — : meta() , data()
635 Пустое тело функции.
```

<a id="sym-152247"></a>

## FOneSkyCreateProjectResponse::FOneSkyCreateProjectResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 638 · function

```
FOneSkyCreateProjectResponse::FOneSkyCreateProjectResponse(ENoInit)
```

AST · строки 638–638

```
638 Пустое тело функции.
```

<a id="sym-152248"></a>

## FOneSkyListProjectLanguagesResponseMeta::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 649 · prototype

```
FOneSkyListProjectLanguagesResponseMeta::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152249"></a>

## FOneSkyListProjectLanguagesResponseMeta::FOneSkyListProjectLanguagesResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 658 · function

```
FOneSkyListProjectLanguagesResponseMeta::FOneSkyListProjectLanguagesResponseMeta()
```

AST · строки 658–661

```
659 Инициализирует — : status(-1) , record_count(-1)
661 Пустое тело функции.
```

<a id="sym-152250"></a>

## FOneSkyListProjectLanguagesResponseMeta::FOneSkyListProjectLanguagesResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 664 · function

```
FOneSkyListProjectLanguagesResponseMeta::FOneSkyListProjectLanguagesResponseMeta(ENoInit)
```

AST · строки 664–664

```
664 Пустое тело функции.
```

<a id="sym-152251"></a>

## FOneSkyListProjectLanguagesResponseDataItem::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 670 · prototype

```
FOneSkyListProjectLanguagesResponseDataItem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152252"></a>

## FOneSkyListProjectLanguagesResponseDataItem::FOneSkyListProjectLanguagesResponseDataItem

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 697 · function

```
FOneSkyListProjectLanguagesResponseDataItem::FOneSkyListProjectLanguagesResponseDataItem()
```

AST · строки 697–706

```
698 Инициализирует — : code("") , english_name("") , local_name("") , locale("") , region("") , is_base_language(false) , is_ready_to_publish(false) , translation_progress("")
706 Пустое тело функции.
```

<a id="sym-152253"></a>

## FOneSkyListProjectLanguagesResponseDataItem::FOneSkyListProjectLanguagesResponseDataItem

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 709 · function

```
FOneSkyListProjectLanguagesResponseDataItem::FOneSkyListProjectLanguagesResponseDataItem(ENoInit)
```

AST · строки 709–709

```
709 Пустое тело функции.
```

<a id="sym-152254"></a>

## FOneSkyListProjectLanguagesResponse::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 719 · prototype

```
FOneSkyListProjectLanguagesResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152255"></a>

## FOneSkyListProjectLanguagesResponse::FOneSkyListProjectLanguagesResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 728 · function

```
FOneSkyListProjectLanguagesResponse::FOneSkyListProjectLanguagesResponse()
```

AST · строки 728–731

```
729 Инициализирует — : meta() , data()
731 Пустое тело функции.
```

<a id="sym-152256"></a>

## FOneSkyListProjectLanguagesResponse::FOneSkyListProjectLanguagesResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 734 · function

```
FOneSkyListProjectLanguagesResponse::FOneSkyListProjectLanguagesResponse(ENoInit)
```

AST · строки 734–734

```
734 Пустое тело функции.
```

<a id="sym-152257"></a>

## FOneSkyTranslationStatusResponseMeta::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 745 · prototype

```
FOneSkyTranslationStatusResponseMeta::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152258"></a>

## FOneSkyTranslationStatusResponseMeta::FOneSkyTranslationStatusResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 751 · function

```
FOneSkyTranslationStatusResponseMeta::FOneSkyTranslationStatusResponseMeta()
```

AST · строки 751–753

```
752 Инициализирует — : status(-1)
753 Пустое тело функции.
```

<a id="sym-152259"></a>

## FOneSkyTranslationStatusResponseMeta::FOneSkyTranslationStatusResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 756 · function

```
FOneSkyTranslationStatusResponseMeta::FOneSkyTranslationStatusResponseMeta(ENoInit)
```

AST · строки 756–756

```
756 Пустое тело функции.
```

<a id="sym-152260"></a>

## FOneSkyTranslationStatusResponseLocale::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 763 · prototype

```
FOneSkyTranslationStatusResponseLocale::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152261"></a>

## FOneSkyTranslationStatusResponseLocale::FOneSkyTranslationStatusResponseLocale

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 781 · function

```
FOneSkyTranslationStatusResponseLocale::FOneSkyTranslationStatusResponseLocale()
```

AST · строки 781–787

```
782 Инициализирует — : code("") , english_name("") , local_name("") , locale("") , region("")
787 Пустое тело функции.
```

<a id="sym-152262"></a>

## FOneSkyTranslationStatusResponseLocale::FOneSkyTranslationStatusResponseLocale

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 790 · function

```
FOneSkyTranslationStatusResponseLocale::FOneSkyTranslationStatusResponseLocale(ENoInit)
```

AST · строки 790–790

```
790 Пустое тело функции.
```

<a id="sym-152263"></a>

## FOneSkyTranslationStatusResponseData::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 796 · prototype

```
FOneSkyTranslationStatusResponseData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152264"></a>

## FOneSkyTranslationStatusResponseData::FOneSkyTranslationStatusResponseData

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 814 · function

```
FOneSkyTranslationStatusResponseData::FOneSkyTranslationStatusResponseData()
```

AST · строки 814–820

```
815 Инициализирует — : file_name("") , locale() , progress("") , string_count(-1) , word_count(-1)
820 Пустое тело функции.
```

<a id="sym-152265"></a>

## FOneSkyTranslationStatusResponseData::FOneSkyTranslationStatusResponseData

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 823 · function

```
FOneSkyTranslationStatusResponseData::FOneSkyTranslationStatusResponseData(ENoInit)
```

AST · строки 823–823

```
823 Пустое тело функции.
```

<a id="sym-152266"></a>

## FOneSkyTranslationStatusResponse::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 833 · prototype

```
FOneSkyTranslationStatusResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152267"></a>

## FOneSkyTranslationStatusResponse::FOneSkyTranslationStatusResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 842 · function

```
FOneSkyTranslationStatusResponse::FOneSkyTranslationStatusResponse()
```

AST · строки 842–845

```
843 Инициализирует — : meta() , data()
845 Пустое тело функции.
```

<a id="sym-152268"></a>

## FOneSkyTranslationStatusResponse::FOneSkyTranslationStatusResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 848 · function

```
FOneSkyTranslationStatusResponse::FOneSkyTranslationStatusResponse(ENoInit)
```

AST · строки 848–848

```
848 Пустое тело функции.
```

<a id="sym-152269"></a>

## FOneSkyListUploadedFilesResponseMeta::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 859 · prototype

```
FOneSkyListUploadedFilesResponseMeta::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152270"></a>

## FOneSkyListUploadedFilesResponseMeta::FOneSkyListUploadedFilesResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 883 · function

```
FOneSkyListUploadedFilesResponseMeta::FOneSkyListUploadedFilesResponseMeta()
```

AST · строки 883–891

```
884 Инициализирует — : status(-1) , record_count(-1) , page_count(-1) , next_page(TEXT("")) , prev_page(TEXT("")) , first_page(TEXT("")) , last_page(TEXT(""))
891 Пустое тело функции.
```

<a id="sym-152271"></a>

## FOneSkyListUploadedFilesResponseMeta::FOneSkyListUploadedFilesResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 894 · function

```
FOneSkyListUploadedFilesResponseMeta::FOneSkyListUploadedFilesResponseMeta(ENoInit)
```

AST · строки 894–894

```
894 Пустое тело функции.
```

<a id="sym-152272"></a>

## FOneSkyListUploadedFilesResponseLastImport::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 900 · prototype

```
FOneSkyListUploadedFilesResponseLastImport::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152273"></a>

## FOneSkyListUploadedFilesResponseLastImport::FOneSkyListUploadedFilesResponseLastImport

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 909 · function

```
FOneSkyListUploadedFilesResponseLastImport::FOneSkyListUploadedFilesResponseLastImport()
```

AST · строки 909–912

```
910 Инициализирует — : id(-1) , status("")
912 Пустое тело функции.
```

<a id="sym-152274"></a>

## FOneSkyListUploadedFilesResponseLastImport::FOneSkyListUploadedFilesResponseLastImport

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 915 · function

```
FOneSkyListUploadedFilesResponseLastImport::FOneSkyListUploadedFilesResponseLastImport(ENoInit)
```

AST · строки 915–915

```
915 Пустое тело функции.
```

<a id="sym-152275"></a>

## FOneSkyListUploadedFilesResponseDataItem::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 922 · prototype

```
FOneSkyListUploadedFilesResponseDataItem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152276"></a>

## FOneSkyListUploadedFilesResponseDataItem::FOneSkyListUploadedFilesResponseDataItem

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 940 · function

```
FOneSkyListUploadedFilesResponseDataItem::FOneSkyListUploadedFilesResponseDataItem()
```

AST · строки 940–946

```
941 Инициализирует — : file_name("") , string_count(-1) , last_import() , uploaded_at("") , uploaded_at_timestamp(-1)
946 Пустое тело функции.
```

<a id="sym-152277"></a>

## FOneSkyListUploadedFilesResponseDataItem::FOneSkyListUploadedFilesResponseDataItem

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 949 · function

```
FOneSkyListUploadedFilesResponseDataItem::FOneSkyListUploadedFilesResponseDataItem(ENoInit)
```

AST · строки 949–949

```
949 Пустое тело функции.
```

<a id="sym-152278"></a>

## FOneSkyListUploadedFilesResponse::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 959 · prototype

```
FOneSkyListUploadedFilesResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152279"></a>

## FOneSkyListUploadedFilesResponse::FOneSkyListUploadedFilesResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 968 · function

```
FOneSkyListUploadedFilesResponse::FOneSkyListUploadedFilesResponse()
```

AST · строки 968–971

```
969 Инициализирует — : meta() , data()
971 Пустое тело функции.
```

<a id="sym-152280"></a>

## FOneSkyListUploadedFilesResponse::FOneSkyListUploadedFilesResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 974 · function

```
FOneSkyListUploadedFilesResponse::FOneSkyListUploadedFilesResponse(ENoInit)
```

AST · строки 974–974

```
974 Пустое тело функции.
```

<a id="sym-152281"></a>

## FOneSkyUploadFileResponseMeta::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 984 · prototype

```
FOneSkyUploadFileResponseMeta::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152282"></a>

## FOneSkyUploadFileResponseMeta::FOneSkyUploadFileResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 990 · function

```
FOneSkyUploadFileResponseMeta::FOneSkyUploadFileResponseMeta()
```

AST · строки 990–992

```
991 Инициализирует — : status(-1)
992 Пустое тело функции.
```

<a id="sym-152283"></a>

## FOneSkyUploadFileResponseMeta::FOneSkyUploadFileResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 995 · function

```
FOneSkyUploadFileResponseMeta::FOneSkyUploadFileResponseMeta(ENoInit)
```

AST · строки 995–995

```
995 Пустое тело функции.
```

<a id="sym-152284"></a>

## FOneSkyUploadFileResponseLanguage::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1002 · prototype

```
FOneSkyUploadFileResponseLanguage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152285"></a>

## FOneSkyUploadFileResponseLanguage::FOneSkyUploadFileResponseLanguage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1020 · function

```
FOneSkyUploadFileResponseLanguage::FOneSkyUploadFileResponseLanguage()
```

AST · строки 1020–1026

```
1021 Инициализирует — : code("") , english_name("") , local_name("") , locale("") , region("")
1026 Пустое тело функции.
```

<a id="sym-152286"></a>

## FOneSkyUploadFileResponseLanguage::FOneSkyUploadFileResponseLanguage

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1029 · function

```
FOneSkyUploadFileResponseLanguage::FOneSkyUploadFileResponseLanguage(ENoInit)
```

AST · строки 1029–1029

```
1029 Пустое тело функции.
```

<a id="sym-152287"></a>

## FOneSkyUploadedFileResponseImport::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1035 · prototype

```
FOneSkyUploadedFileResponseImport::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152288"></a>

## FOneSkyUploadedFileResponseImport::FOneSkyUploadedFileResponseImport

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1047 · function

```
FOneSkyUploadedFileResponseImport::FOneSkyUploadedFileResponseImport()
```

AST · строки 1047–1051

```
1048 Инициализирует — : id(-1) , created_at("") , created_at_timestamp(-1)
1051 Пустое тело функции.
```

<a id="sym-152289"></a>

## FOneSkyUploadedFileResponseImport::FOneSkyUploadedFileResponseImport

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1054 · function

```
FOneSkyUploadedFileResponseImport::FOneSkyUploadedFileResponseImport(ENoInit)
```

AST · строки 1054–1054

```
1054 Пустое тело функции.
```

<a id="sym-152290"></a>

## FOneSkyUploadFileResponseData::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1060 · prototype

```
FOneSkyUploadFileResponseData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152291"></a>

## FOneSkyUploadFileResponseData::FOneSkyUploadFileResponseData

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1075 · function

```
FOneSkyUploadFileResponseData::FOneSkyUploadFileResponseData()
```

AST · строки 1075–1080

```
1076 Инициализирует — : name("") , format("") , language() , import()
1080 Пустое тело функции.
```

<a id="sym-152292"></a>

## FOneSkyUploadFileResponseData::FOneSkyUploadFileResponseData

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1083 · function

```
FOneSkyUploadFileResponseData::FOneSkyUploadFileResponseData(ENoInit)
```

AST · строки 1083–1083

```
1083 Пустое тело функции.
```

<a id="sym-152293"></a>

## FOneSkyUploadFileResponse::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1093 · prototype

```
FOneSkyUploadFileResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152294"></a>

## FOneSkyUploadFileResponse::FOneSkyUploadFileResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1102 · function

```
FOneSkyUploadFileResponse::FOneSkyUploadFileResponse()
```

AST · строки 1102–1105

```
1103 Инициализирует — : meta() , data()
1105 Пустое тело функции.
```

<a id="sym-152295"></a>

## FOneSkyUploadFileResponse::FOneSkyUploadFileResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1108 · function

```
FOneSkyUploadFileResponse::FOneSkyUploadFileResponse(ENoInit)
```

AST · строки 1108–1108

```
1108 Пустое тело функции.
```

<a id="sym-152296"></a>

## FOneSkyListPhraseCollectionsResponseMeta::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1119 · prototype

```
FOneSkyListPhraseCollectionsResponseMeta::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152297"></a>

## FOneSkyListPhraseCollectionsResponseMeta::FOneSkyListPhraseCollectionsResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1143 · function

```
FOneSkyListPhraseCollectionsResponseMeta::FOneSkyListPhraseCollectionsResponseMeta()
```

AST · строки 1143–1151

```
1144 Инициализирует — : status(-1) , record_count(-1) , page_count(-1) , next_page(TEXT("")) , prev_page(TEXT("")) , first_page(TEXT("")) , last_page(TEXT(""))
1151 Пустое тело функции.
```

<a id="sym-152298"></a>

## FOneSkyListPhraseCollectionsResponseMeta::FOneSkyListPhraseCollectionsResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1154 · function

```
FOneSkyListPhraseCollectionsResponseMeta::FOneSkyListPhraseCollectionsResponseMeta(ENoInit)
```

AST · строки 1154–1154

```
1154 Пустое тело функции.
```

<a id="sym-152299"></a>

## FOneSkyListPhraseCollectionsResponseDataItem::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1160 · prototype

```
FOneSkyListPhraseCollectionsResponseDataItem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152300"></a>

## FOneSkyListPhraseCollectionsResponseDataItem::FOneSkyListPhraseCollectionsResponseDataItem

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1172 · function

```
FOneSkyListPhraseCollectionsResponseDataItem::FOneSkyListPhraseCollectionsResponseDataItem()
```

AST · строки 1172–1176

```
1173 Инициализирует — : key("") , created_at("") , created_at_timestamp(-1)
1176 Пустое тело функции.
```

<a id="sym-152301"></a>

## FOneSkyListPhraseCollectionsResponseDataItem::FOneSkyListPhraseCollectionsResponseDataItem

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1179 · function

```
FOneSkyListPhraseCollectionsResponseDataItem::FOneSkyListPhraseCollectionsResponseDataItem(ENoInit)
```

AST · строки 1179–1179

```
1179 Пустое тело функции.
```

<a id="sym-152302"></a>

## FOneSkyListPhraseCollectionsResponse::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1189 · prototype

```
FOneSkyListPhraseCollectionsResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152303"></a>

## FOneSkyListPhraseCollectionsResponse::FOneSkyListPhraseCollectionsResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1198 · function

```
FOneSkyListPhraseCollectionsResponse::FOneSkyListPhraseCollectionsResponse()
```

AST · строки 1198–1201

```
1199 Инициализирует — : meta() , data()
1201 Пустое тело функции.
```

<a id="sym-152304"></a>

## FOneSkyListPhraseCollectionsResponse::FOneSkyListPhraseCollectionsResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1204 · function

```
FOneSkyListPhraseCollectionsResponse::FOneSkyListPhraseCollectionsResponse(ENoInit)
```

AST · строки 1204–1204

```
1204 Пустое тело функции.
```

<a id="sym-152305"></a>

## FOneSkyShowImportTaskResponseMeta::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1215 · prototype

```
FOneSkyShowImportTaskResponseMeta::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152306"></a>

## FOneSkyShowImportTaskResponseMeta::FOneSkyShowImportTaskResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1221 · function

```
FOneSkyShowImportTaskResponseMeta::FOneSkyShowImportTaskResponseMeta()
```

AST · строки 1221–1223

```
1222 Инициализирует — : status(-1)
1223 Пустое тело функции.
```

<a id="sym-152307"></a>

## FOneSkyShowImportTaskResponseMeta::FOneSkyShowImportTaskResponseMeta

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1226 · function

```
FOneSkyShowImportTaskResponseMeta::FOneSkyShowImportTaskResponseMeta(ENoInit)
```

AST · строки 1226–1226

```
1226 Пустое тело функции.
```

<a id="sym-152308"></a>

## FOneSkyShowImportTaskResponseLocale::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1232 · prototype

```
FOneSkyShowImportTaskResponseLocale::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152309"></a>

## FOneSkyShowImportTaskResponseLocale::FOneSkyShowImportTaskResponseLocale

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1250 · function

```
FOneSkyShowImportTaskResponseLocale::FOneSkyShowImportTaskResponseLocale()
```

AST · строки 1250–1256

```
1251 Инициализирует — : code("") , english_name("") , local_name("") , locale("") , region("")
1256 Пустое тело функции.
```

<a id="sym-152310"></a>

## FOneSkyShowImportTaskResponseLocale::FOneSkyShowImportTaskResponseLocale

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1259 · function

```
FOneSkyShowImportTaskResponseLocale::FOneSkyShowImportTaskResponseLocale(ENoInit)
```

AST · строки 1259–1259

```
1259 Пустое тело функции.
```

<a id="sym-152311"></a>

## FOneSkyShowImportTaskResponseFile::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1266 · prototype

```
FOneSkyShowImportTaskResponseFile::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152312"></a>

## FOneSkyShowImportTaskResponseFile::FOneSkyShowImportTaskResponseFile

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1278 · function

```
FOneSkyShowImportTaskResponseFile::FOneSkyShowImportTaskResponseFile()
```

AST · строки 1278–1282

```
1279 Инициализирует — : name("") , format("") , locale()
1282 Пустое тело функции.
```

<a id="sym-152313"></a>

## FOneSkyShowImportTaskResponseFile::FOneSkyShowImportTaskResponseFile

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1285 · function

```
FOneSkyShowImportTaskResponseFile::FOneSkyShowImportTaskResponseFile(ENoInit)
```

AST · строки 1285–1285

```
1285 Пустое тело функции.
```

<a id="sym-152314"></a>

## FOneSkyShowImportTaskResponseData::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1291 · prototype

```
FOneSkyShowImportTaskResponseData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152315"></a>

## FOneSkyShowImportTaskResponseData::FOneSkyShowImportTaskResponseData

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1315 · function

```
FOneSkyShowImportTaskResponseData::FOneSkyShowImportTaskResponseData()
```

AST · строки 1315–1323

```
1316 Инициализирует — : id(-1) , file() , string_count(-1) , word_count(-1) , status("") , created_at("") , created_at_timestamp(-1)
1323 Пустое тело функции.
```

<a id="sym-152316"></a>

## FOneSkyShowImportTaskResponseData::FOneSkyShowImportTaskResponseData

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1326 · function

```
FOneSkyShowImportTaskResponseData::FOneSkyShowImportTaskResponseData(ENoInit)
```

AST · строки 1326–1326

```
1326 Пустое тело функции.
```

<a id="sym-152317"></a>

## FOneSkyShowImportTaskResponse::GENERATED_USTRUCT_BODY

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1336 · prototype

```
FOneSkyShowImportTaskResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-152318"></a>

## FOneSkyShowImportTaskResponse::FOneSkyShowImportTaskResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1345 · function

```
FOneSkyShowImportTaskResponse::FOneSkyShowImportTaskResponse()
```

AST · строки 1345–1348

```
1346 Инициализирует — : meta() , data()
1348 Пустое тело функции.
```

<a id="sym-152319"></a>

## FOneSkyShowImportTaskResponse::FOneSkyShowImportTaskResponse

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceResponseTypes.h, строка 1351 · function

```
FOneSkyShowImportTaskResponse::FOneSkyShowImportTaskResponse(ENoInit)
```

AST · строки 1351–1351

```
1351 Пустое тело функции.
```

<a id="sym-152320"></a>

## FOneSkyLocalizationServiceRevision::GetRevisionNumber

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceRevision.cpp, строка 7 · function

```
int32 FOneSkyLocalizationServiceRevision::GetRevisionNumber() const
```

AST · строки 7–10

```
9 Возвращает RevisionNumber
```

<a id="sym-152321"></a>

## FOneSkyLocalizationServiceRevision::GetRevision

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceRevision.cpp, строка 12 · function

```
const FString & FOneSkyLocalizationServiceRevision::GetRevision() const
```

Границы Ctags · строки 12–15

```
14 Возвращает Revision
```

<a id="sym-152322"></a>

## FOneSkyLocalizationServiceRevision::GetUserName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceRevision.cpp, строка 17 · function

```
const FString & FOneSkyLocalizationServiceRevision::GetUserName() const
```

Границы Ctags · строки 17–20

```
19 Возвращает UserName
```

<a id="sym-152323"></a>

## FOneSkyLocalizationServiceRevision::GetDate

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceRevision.cpp, строка 22 · function

```
const FDateTime & FOneSkyLocalizationServiceRevision::GetDate() const
```

Границы Ctags · строки 22–25

```
24 Возвращает Date
```

<a id="sym-152324"></a>

## FOneSkyLocalizationServiceRevision::FOneSkyLocalizationServiceRevision

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceRevision.h, строка 11 · function

```
FOneSkyLocalizationServiceRevision::FOneSkyLocalizationServiceRevision()
```

AST · строки 11–15

```
12 Инициализирует — : RevisionNumber(0) , Date(0)
14 Пустое тело функции.
```

<a id="sym-152325"></a>

## FOneSkyLocalizationServiceRevision::GetRevisionNumber

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceRevision.h, строка 18 · prototype

```
int32 FOneSkyLocalizationServiceRevision::GetRevisionNumber() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152320)

Комментарий исходника

```
ILocalizationServiceRevision interface
```

<a id="sym-152326"></a>

## FOneSkyLocalizationServiceRevision::GetRevision

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceRevision.h, строка 19 · prototype

```
const FString & FOneSkyLocalizationServiceRevision::GetRevision() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152321)

<a id="sym-152327"></a>

## FOneSkyLocalizationServiceRevision::GetUserName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceRevision.h, строка 20 · prototype

```
const FString & FOneSkyLocalizationServiceRevision::GetUserName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152322)

<a id="sym-152328"></a>

## FOneSkyLocalizationServiceRevision::GetDate

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceRevision.h, строка 21 · prototype

```
const FDateTime & FOneSkyLocalizationServiceRevision::GetDate() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152323)

<a id="sym-152329"></a>

## UOneSkyLocalizationTargetSettings::UOneSkyLocalizationTargetSettings

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.cpp, строка 20 · function

```
UOneSkyLocalizationTargetSettings::UOneSkyLocalizationTargetSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–24

```
21 Инициализирует — : Super(ObjectInitializer)
22 Пустое тело функции.
```

<a id="sym-152330"></a>

## FOneSkyLocalizationServiceSettings::GetConnectionName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.cpp, строка 27 · function

```
const FString & FOneSkyLocalizationServiceSettings::GetConnectionName() const
```

Границы Ctags · строки 27–31

```
29 Объявляет — FScopeLock ScopeLock(&CriticalSection);
30 Возвращает ConnectionInfo.Name
```

<a id="sym-152331"></a>

## FOneSkyLocalizationServiceSettings::LoadSettings

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.cpp, строка 33 · function

```
void FOneSkyLocalizationServiceSettings::LoadSettings()
```

AST · строки 33–131

```
35 Объявляет — FScopeLock ScopeLock(&CriticalSection);
36 Объявляет — const FString& IniFile = LocalizationServiceHelpers::GetSettingsIni();
38 Вызывает GConfig->GetString(*OneSkySettingsConstants::SettingsSection, TEXT("ConnectionName"), ConnectionInfo.Name, IniFile)
39 Вызывает GConfig->GetString(*OneSkySettingsConstants::SettingsSection, TEXT("ConnectionApiKey"), ConnectionInfo.ApiKey, IniFile)
40 Вызывает GConfig->GetString(*OneSkySettingsConstants::SettingsSection, TEXT("ConnectionApiSecret"), ConnectionInfo.ApiSecret, IniFile)
42 Записывает в bSaveSecretKey значение !ConnectionInfo.ApiSecret.IsEmpty()
45 Если (ConnectionInfo.ApiKey.IsEmpty() && ConnectionInfo.ApiSecret.IsEmpty())
47   Объявляет — TArray<FString> CredentialsFileNames;
49   Объявляет — const FString CredentialsExtension = TEXT("credentials");
50   Объявляет — FString CredentialsFolderPath = FPaths::EnginePluginsDir() / "Developer" / "OneSkyLocalizationService" / "Credentials";
52   Объявляет — const FString DirectoryToSearchWildcard = FString::Printf(TEXT("%s/*"), *CredentialsFolderPath);
53   Объявляет — TArray<FString> CredentialsFolders;
54   Вызывает CredentialsFolders.AddUnique(CredentialsFolderPath)
55   Вызывает IFileManager::Get().FindFiles(CredentialsFolders, *DirectoryToSearchWildcard, false, true)
56   Перебор — for (FString CredentialsFolder : CredentialsFolders)
59     Записывает в CredentialsFolder значение CredentialsFolderPath / CredentialsFolder
60     Объявляет — const FString SubFolderCredentialFileWildcard = FString::Printf(TEXT("%s/*.%s"), *CredentialsFolder, *CredentialsExtension);
62     Объявляет — TArray<FString> CurrentFolderCredentialsFileNames;
63     Вызывает IFileManager::Get().FindFiles(CurrentFolderCredentialsFileNames, *SubFolderCredentialFileWildcard, true, false)
65     Перебор — for (FString& CurrentFolderCredentialsFileName : CurrentFolderCredentialsFileNames)
68       Записывает в CurrentFolderCredentialsFileName значение CredentialsFolder / CurrentFolderCredentialsFileName
69       Вызывает CredentialsFileNames.AddUnique(CurrentFolderCredentialsFileName)
73   Перебор — for (FString CredentialsFile : CredentialsFileNames)
76     Объявляет — FString FileContents;
77     Если (!FFileHelper::LoadFileToString(FileContents, *CredentialsFile))
79       Вызывает UE_LOGF(LogLocalizationService, Log, "Failed to load OneSky credentials file %ls.", *CredentialsFile)
80       Переходит к следующей итерации — continue;
84     Объявляет — TSharedPtr<FJsonObject> JSONObject;
86     Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create(FileContents);
88     Если (!FJsonSerializer::Deserialize(Reader, JSONObject) || !JSONObject.IsValid())
90       Вызывает UE_LOGF(LogLocalizationService, Log, "Invalid JSON in OneSky credentials file %ls.", *CredentialsFile)
91       Переходит к следующей итерации — continue;
94     Объявляет — TArray<TSharedPtr<FJsonValue> > CredentialsArray = JSONObject->GetArrayField(TEXT("Credentials"));
96     Перебор — for (TSharedPtr<FJsonValue> CredentialsItem : CredentialsArray)
98       Объявляет — bool bFoundCredentials = false;
99       Объявляет — const TSharedPtr<FJsonObject>& CredentialsObject = CredentialsItem->AsObject();
100       Если (CredentialsObject->HasTypedField<EJson::String>(TEXT("Name")))
102         Записывает в ConnectionInfo.Name значение CredentialsObject->GetStringField(TEXT("Name"))
105       Если (CredentialsObject->HasTypedField<EJson::String>(TEXT("ApiKey")))
107         Записывает в ConnectionInfo.ApiKey значение CredentialsObject->GetStringField(TEXT("ApiKey"))
108         Записывает в bFoundCredentials значение true
110       Иначе
112         Вызывает UE_LOGF(LogLocalizationService, Log, "Credentials file %ls is missing ApiKey for connection name %ls", *CredentialsFile, *ConnectionInfo.Name)
115       Если (CredentialsObject->HasTypedField<EJson::String>(TEXT("ApiSecret")))
117         Записывает в ConnectionInfo.ApiSecret значение CredentialsObject->GetStringField(TEXT("ApiSecret"))
119       Иначе
121         Вызывает UE_LOGF(LogLocalizationService, Log, "Credentials file %ls is missing ApiSecret for connection name %ls", *CredentialsFile, *ConnectionInfo.Name)
124       Если (bFoundCredentials)
126         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-152332"></a>

## FOneSkyLocalizationServiceSettings::SaveSettings

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.cpp, строка 133 · function

```
void FOneSkyLocalizationServiceSettings::SaveSettings() const
```

AST · строки 133–148

```
135 Объявляет — FScopeLock ScopeLock(&CriticalSection);
136 Объявляет — const FString& IniFile = LocalizationServiceHelpers::GetSettingsIni();
137 Вызывает GConfig->SetString(*OneSkySettingsConstants::SettingsSection, TEXT("ConnectionName"), *ConnectionInfo.Name, IniFile)
138 Вызывает GConfig->SetString(*OneSkySettingsConstants::SettingsSection, TEXT("ConnectionApiKey"), *ConnectionInfo.ApiKey, IniFile)
141 Объявляет — FString SecretKeyToSave = ConnectionInfo.ApiSecret;
142 Если (!bSaveSecretKey)
144   Записывает в SecretKeyToSave значение ""
147 Вызывает GConfig->SetString(*OneSkySettingsConstants::SettingsSection, TEXT("ConnectionApiSecret"), *SecretKeyToSave, IniFile)
```

<a id="sym-152333"></a>

## FOneSkyLocalizationServiceSettings::GetConnectionInfo

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.cpp, строка 150 · function

```
FOneSkyConnectionInfo FOneSkyLocalizationServiceSettings::GetConnectionInfo() const
```

AST · строки 150–156

```
152 Вызывает check(IsInGameThread())
153 Объявляет — FOneSkyConnectionInfo OutConnectionInfo = ConnectionInfo;
155 Возвращает OutConnectionInfo
```

<a id="sym-152334"></a>

## FOneSkyLocalizationServiceSettings::GetSettingsForTarget

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.cpp, строка 158 · function

```
FOneSkyLocalizationTargetSetting * FOneSkyLocalizationServiceSettings::GetSettingsForTarget(FGuid TargetGuid,bool bCreateIfNotFound)
```

AST · строки 158–177

```
160 Объявляет — FScopeLock ScopeLock(&CriticalSection);
161 Вызывает TargetSettingsObject->LoadConfig()
163 Объявляет — FOneSkyLocalizationTargetSetting* Settings = TargetSettingsObject->TargetSettings.FindByPredicate([&](const FOneSkyLocalizationTargetSetting& Setting) { return Setting.TargetGuid == TargetGuid; });
168 Если (!Settings && bCreateIfNotFound)
170   Объявляет — FOneSkyLocalizationTargetSetting NewSettings;
171   Записывает в NewSettings.TargetGuid значение TargetGuid
172   Объявляет — int32 NewIndex = TargetSettingsObject->TargetSettings.Add(NewSettings);
173   Записывает в Settings значение &(TargetSettingsObject->TargetSettings[NewIndex])
176 Возвращает Settings
```

<a id="sym-152335"></a>

## FOneSkyLocalizationServiceSettings::GetSettingsForTarget::__anon20ca026e0102

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.cpp, строка 164 · function

```
FOneSkyLocalizationServiceSettings::GetSettingsForTarget::__anon20ca026e0102(const FOneSkyLocalizationTargetSetting& Setting)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [&]
165 Возвращает Setting.TargetGuid == TargetGuid
```

<a id="sym-152336"></a>

## FOneSkyLocalizationServiceSettings::SetSettingsForTarget

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.cpp, строка 179 · function

```
void FOneSkyLocalizationServiceSettings::SetSettingsForTarget(FGuid TargetGuid,int32 ProjectId,FString FileName)
```

AST · строки 179–199

```
181 Объявляет — FScopeLock ScopeLock(&CriticalSection);
182 Объявляет — FOneSkyLocalizationTargetSetting* Settings = TargetSettingsObject->TargetSettings.FindByPredicate([&](const FOneSkyLocalizationTargetSetting& Setting) { return Setting.TargetGuid == TargetGuid; });
187 Если (!Settings)
189   Объявляет — FOneSkyLocalizationTargetSetting NewSettings;
190   Записывает в NewSettings.TargetGuid значение TargetGuid
191   Объявляет — int32 NewIndex = TargetSettingsObject->TargetSettings.Add(NewSettings);
192   Записывает в Settings значение &(TargetSettingsObject->TargetSettings[NewIndex])
195 Записывает в Settings->OneSkyProjectId значение ProjectId
196 Записывает в Settings->OneSkyFileName значение FileName
198 Вызывает TargetSettingsObject->SaveConfig()
```

<a id="sym-152337"></a>

## FOneSkyLocalizationServiceSettings::SetSettingsForTarget::__anon20ca026e0202

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.cpp, строка 183 · function

```
FOneSkyLocalizationServiceSettings::SetSettingsForTarget::__anon20ca026e0202(const FOneSkyLocalizationTargetSetting& Setting)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [&]
184 Возвращает Setting.TargetGuid == TargetGuid
```

<a id="sym-152338"></a>

## FOneSkyLocalizationTargetSetting::FOneSkyLocalizationTargetSetting

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.h, строка 16 · function

```
GENERATED_USTRUCT_BODY () FOneSkyLocalizationTargetSetting::FOneSkyLocalizationTargetSetting()
```

AST · строки 16–16

```
16 Инициализирует — : OneSkyProjectId(INDEX_NONE)
16 Пустое тело функции.
```

<a id="sym-152339"></a>

## FOneSkyLocalizationServiceSettings::FOneSkyLocalizationServiceSettings

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.h, строка 56 · function

```
FOneSkyLocalizationServiceSettings::FOneSkyLocalizationServiceSettings()
```

AST · строки 56–59

```
56 Инициализирует — : bSaveSecretKey(false)
58 Записывает в TargetSettingsObject значение NewObject<UOneSkyLocalizationTargetSettings>()
```

<a id="sym-152340"></a>

## FOneSkyLocalizationServiceSettings::GetConnectionName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.h, строка 62 · prototype

```
const FString & FOneSkyLocalizationServiceSettings::GetConnectionName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152330)

Комментарий исходника

```
Get the OneSky connection name
```

<a id="sym-152341"></a>

## FOneSkyLocalizationServiceSettings::LoadSettings

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.h, строка 65 · prototype

```
void FOneSkyLocalizationServiceSettings::LoadSettings()
```

[Разбор связанной реализации](symbols-0153.md#sym-152331)

Комментарий исходника

```
Load settings from ini file
```

<a id="sym-152342"></a>

## FOneSkyLocalizationServiceSettings::SaveSettings

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.h, строка 68 · prototype

```
void FOneSkyLocalizationServiceSettings::SaveSettings() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152332)

Комментарий исходника

```
Save settings to ini file
```

<a id="sym-152343"></a>

## FOneSkyLocalizationServiceSettings::GetConnectionInfo

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.h, строка 71 · prototype

```
FOneSkyConnectionInfo FOneSkyLocalizationServiceSettings::GetConnectionInfo() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152333)

Комментарий исходника

```
Get the credentials we use to access the server - only call on the game thread
```

<a id="sym-152344"></a>

## FOneSkyLocalizationServiceSettings::SetApiKey

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.h, строка 74 · function

```
void FOneSkyLocalizationServiceSettings::SetApiKey(FString InApiKey)
```

AST · строки 74–78

```
76 Вызывает check(IsInGameThread())
77 Записывает в ConnectionInfo.ApiKey значение InApiKey
```

<a id="sym-152345"></a>

## FOneSkyLocalizationServiceSettings::SetApiSecret

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.h, строка 81 · function

```
void FOneSkyLocalizationServiceSettings::SetApiSecret(FString InApiSecret)
```

AST · строки 81–85

```
83 Вызывает check(IsInGameThread())
84 Записывает в ConnectionInfo.ApiSecret значение InApiSecret
```

<a id="sym-152346"></a>

## FOneSkyLocalizationServiceSettings::SetSaveSecretKey

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.h, строка 88 · function

```
void FOneSkyLocalizationServiceSettings::SetSaveSecretKey(bool InSaveSecretKey)
```

AST · строки 88–92

```
90 Вызывает check(IsInGameThread())
91 Записывает в bSaveSecretKey значение InSaveSecretKey
```

<a id="sym-152347"></a>

## FOneSkyLocalizationServiceSettings::GetSaveSecretKey

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.h, строка 95 · function

```
bool FOneSkyLocalizationServiceSettings::GetSaveSecretKey()
```

AST · строки 95–99

```
97 Вызывает check(IsInGameThread())
98 Возвращает bSaveSecretKey
```

<a id="sym-152348"></a>

## FOneSkyLocalizationServiceSettings::GetSettingsForTarget

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.h, строка 105 · prototype

```
FOneSkyLocalizationTargetSetting * FOneSkyLocalizationServiceSettings::GetSettingsForTarget(FGuid TargetGuid,bool bCreateIfNotFound=false)
```

[Разбор связанной реализации](symbols-0153.md#sym-152334)

Комментарий исходника

```
Get settings for a specific localization target by it's Guid
@param TargetGuid - the GUID to search for
@param bCreateIfNotFound - Add a new blank settings entry to the array if not found
```

<a id="sym-152349"></a>

## FOneSkyLocalizationServiceSettings::SetSettingsForTarget

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceSettings.h, строка 108 · prototype

```
void FOneSkyLocalizationServiceSettings::SetSettingsForTarget(FGuid TargetGuid,int32 ProjectId,FString FileName)
```

[Разбор связанной реализации](symbols-0153.md#sym-152336)

Комментарий исходника

```
Set settings for a specific localization target by it's Guid
```

<a id="sym-152350"></a>

## FOneSkyLocalizationServiceState::GetHistorySize

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.cpp, строка 9 · function

```
int32 FOneSkyLocalizationServiceState::GetHistorySize() const
```

Возвращает результат History.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает History.Num()
```

<a id="sym-152351"></a>

## FOneSkyLocalizationServiceState::GetHistoryItem

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.cpp, строка 14 · function

```
TSharedPtr<class ILocalizationServiceRevision,ESPMode::ThreadSafe> FOneSkyLocalizationServiceState::GetHistoryItem(int32 HistoryIndex) const
```

AST · строки 14–18

```
16 Вызывает check(History.IsValidIndex(HistoryIndex))
17 Возвращает History[HistoryIndex]
```

<a id="sym-152352"></a>

## FOneSkyLocalizationServiceState::GetIconName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.cpp, строка 20 · function

```
FName FOneSkyLocalizationServiceState::GetIconName() const
```

AST · строки 20–43

```
22 Если (!IsCurrent())
24   Возвращает FName("OneSky.NotAtHeadRevision")
27 Выбор ветви — switch (State)
29   Ветка default
30   Ветка EOneSkyState::Unknown
31     Возвращает NAME_None
32   Ветка EOneSkyState::Untranslated
33     Возвращает FName("OneSky.Untranslated")
34   Ветка EOneSkyState::NotAccepted
35     Возвращает FName("OneSky.NotAccepted")
36   Ветка EOneSkyState::NotFinalized
37     Возвращает FName("OneSky.NotFinalized")
38   Ветка EOneSkyState::Finalized
39     Возвращает FName("OneSky.Finalized")
40   Ветка EOneSkyState::Deprecated
41     Возвращает FName("OneSky.Deprecated")
```

<a id="sym-152353"></a>

## FOneSkyLocalizationServiceState::GetSmallIconName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.cpp, строка 45 · function

```
FName FOneSkyLocalizationServiceState::GetSmallIconName() const
```

AST · строки 45–68

```
47 Если (!IsCurrent())
49   Возвращает FName("OneSky.NotAtHeadRevision_Small")
52 Выбор ветви — switch (State)
54   Ветка default
55   Ветка EOneSkyState::Unknown
56     Возвращает NAME_None
57   Ветка EOneSkyState::Untranslated
58     Возвращает FName("OneSky.Untranslated_Small")
59   Ветка EOneSkyState::NotAccepted
60     Возвращает FName("OneSky.NotAccepted_Small")
61   Ветка EOneSkyState::NotFinalized
62     Возвращает FName("OneSky.NotFinalized_Small")
63   Ветка EOneSkyState::Finalized
64     Возвращает FName("OneSky.Finalized_Small")
65   Ветка EOneSkyState::Deprecated
66     Возвращает FName("OneSky.Deprecated_Small")
```

<a id="sym-152354"></a>

## FOneSkyLocalizationServiceState::GetDisplayName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.cpp, строка 70 · function

```
FText FOneSkyLocalizationServiceState::GetDisplayName() const
```

AST · строки 70–94

```
73 Если ( !IsCurrent() )
75   Возвращает LOCTEXT("NotCurrent", "Not current")
78 Выбор ветви — switch(State)
80   Ветка default
81   Ветка EOneSkyState::Unknown
82     Возвращает LOCTEXT("Unknown", "Unknown to OneSky")
83   Ветка EOneSkyState::Untranslated
84     Возвращает LOCTEXT("Untranslated", "Untranslated in OneSky")
85   Ветка EOneSkyState::NotAccepted
86     Возвращает LOCTEXT("NotAccepted", "Translation not accepted in OneSky")
87   Ветка EOneSkyState::NotFinalized
88     Возвращает LOCTEXT("NotFinalized", "Translation accepted in OneSky")
89   Ветка EOneSkyState::Finalized
90     Возвращает LOCTEXT("Finalized", "Translation finalized in OneSky")
91   Ветка EOneSkyState::Deprecated
92     Возвращает LOCTEXT("Deprecated", "Translation deprecated in OneSky")
```

<a id="sym-152355"></a>

## FOneSkyLocalizationServiceState::GetDisplayTooltip

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.cpp, строка 96 · function

```
FText FOneSkyLocalizationServiceState::GetDisplayTooltip() const
```

AST · строки 96–119

```
98 Если ( !IsCurrent() )
100   Возвращает LOCTEXT("NotCurrent_Tooltip", "The text(s) are not at the latest revision")
103 Выбор ветви — switch(State)
105   Ветка default
106   Ветка EOneSkyState::Unknown
107     Возвращает LOCTEXT("Unknown_Tooltip", "The text(s) status is unknown to OneSky")
108   Ветка EOneSkyState::Untranslated
109     Возвращает LOCTEXT("Untranslated_Tooltip", "The text(s) is known to OneSky, but there is no translation for the given culture.")
110   Ветка EOneSkyState::NotAccepted
111     Возвращает LOCTEXT("NotAccepted_Tooltip", "The text(s) is know to OneSky and there is a translation for the given culture but it is not accepted.")
112   Ветка EOneSkyState::NotFinalized
113     Возвращает LOCTEXT("NotFinalized_Tooltip", "The text(s) is know to OneSky, and a translation for the given culture has been accepted, but not finalized.")
114   Ветка EOneSkyState::Finalized
115     Возвращает LOCTEXT("Finalized_Tooltip", "The text(s) is know to OneSky, and a translation for the given culture has been accepted and finalized.")
116   Ветка EOneSkyState::Deprecated
117     Возвращает LOCTEXT("Deprecated_Tooltip", "The text(s) is know to OneSky, and a translation existed previously but it has been deprecated.")
118 Операция — ;
```

<a id="sym-152356"></a>

## FOneSkyLocalizationServiceState::GetSourceString

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.cpp, строка 121 · function

```
const FString & FOneSkyLocalizationServiceState::GetSourceString() const
```

Границы Ctags · строки 121–124

```
123 Возвращает TranslationId.Source
```

<a id="sym-152357"></a>

## FOneSkyLocalizationServiceState::GetCulture

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.cpp, строка 126 · function

```
const FCulturePtr FOneSkyLocalizationServiceState::GetCulture() const
```

AST · строки 126–129

```
128 Возвращает TranslationId.Culture
```

<a id="sym-152358"></a>

## FOneSkyLocalizationServiceState::GetTimeStamp

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.cpp, строка 132 · function

```
const FDateTime & FOneSkyLocalizationServiceState::GetTimeStamp() const
```

Границы Ctags · строки 132–135

```
134 Возвращает TimeStamp
```

<a id="sym-152359"></a>

## FOneSkyLocalizationServiceState::IsCurrent

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.cpp, строка 137 · function

```
bool FOneSkyLocalizationServiceState::IsCurrent() const
```

Результат определяет оператор == для левого операнда LocalRevNumber и правого операнда OneSkyLatestRevNumber.

AST · строки 137–140

```
139 Возвращает LocalRevNumber == OneSkyLatestRevNumber
```

<a id="sym-152360"></a>

## FOneSkyLocalizationServiceState::IsKnownToLocalizationService

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.cpp, строка 142 · function

```
bool FOneSkyLocalizationServiceState::IsKnownToLocalizationService() const
```

Результат определяет оператор != для левого операнда State и правого операнда EOneSkyState::Unknown.

AST · строки 142–145

```
144 Возвращает State != EOneSkyState::Unknown
```

<a id="sym-152361"></a>

## FOneSkyLocalizationServiceState::CanEdit

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.cpp, строка 147 · function

```
bool FOneSkyLocalizationServiceState::CanEdit() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 147–151

```
150 Возвращает true
```

<a id="sym-152362"></a>

## FOneSkyLocalizationServiceState::IsUnknown

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.cpp, строка 153 · function

```
bool FOneSkyLocalizationServiceState::IsUnknown() const
```

Результат определяет оператор == для левого операнда State и правого операнда EOneSkyState::Unknown.

AST · строки 153–156

```
155 Возвращает State == EOneSkyState::Unknown
```

<a id="sym-152363"></a>

## FOneSkyLocalizationServiceState::IsModified

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.cpp, строка 158 · function

```
bool FOneSkyLocalizationServiceState::IsModified() const
```

AST · строки 158–161

```
160 Возвращает bModifed
```

<a id="sym-152364"></a>

## FOneSkyLocalizationServiceState::FOneSkyLocalizationServiceState

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 37 · function

```
FOneSkyLocalizationServiceState::FOneSkyLocalizationServiceState(const FLocalizationServiceTranslationIdentifier InTranslationId,EOneSkyState::Type InState=EOneSkyState::Unknown)
```

AST · строки 37–45

```
38 Инициализирует — : TranslationId(InTranslationId) , State(InState) , OneSkyLatestRevNumber(INVALID_REVISION) , LocalRevNumber(INVALID_REVISION) , bModifed(false) , TimeStamp(0)
44 Пустое тело функции.
```

<a id="sym-152365"></a>

## FOneSkyLocalizationServiceState::GetHistorySize

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 48 · prototype

```
int32 FOneSkyLocalizationServiceState::GetHistorySize() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152350)

Комментарий исходника

```
ILocalizationServiceState interface
```

<a id="sym-152366"></a>

## FOneSkyLocalizationServiceState::GetHistoryItem

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 49 · prototype

```
TSharedPtr<class ILocalizationServiceRevision,ESPMode::ThreadSafe> FOneSkyLocalizationServiceState::GetHistoryItem(int32 HistoryIndex) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152351)

<a id="sym-152367"></a>

## FOneSkyLocalizationServiceState::GetIconName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 50 · prototype

```
FName FOneSkyLocalizationServiceState::GetIconName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152352)

<a id="sym-152368"></a>

## FOneSkyLocalizationServiceState::GetSmallIconName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 51 · prototype

```
FName FOneSkyLocalizationServiceState::GetSmallIconName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152353)

<a id="sym-152369"></a>

## FOneSkyLocalizationServiceState::GetDisplayName

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 52 · prototype

```
FText FOneSkyLocalizationServiceState::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152354)

<a id="sym-152370"></a>

## FOneSkyLocalizationServiceState::GetDisplayTooltip

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 53 · prototype

```
FText FOneSkyLocalizationServiceState::GetDisplayTooltip() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152355)

<a id="sym-152371"></a>

## FOneSkyLocalizationServiceState::GetSourceString

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 54 · prototype

```
const FString & FOneSkyLocalizationServiceState::GetSourceString() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152356)

<a id="sym-152372"></a>

## FOneSkyLocalizationServiceState::GetCulture

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 55 · prototype

```
const FCulturePtr FOneSkyLocalizationServiceState::GetCulture() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152357)

<a id="sym-152373"></a>

## FOneSkyLocalizationServiceState::GetTimeStamp

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 56 · prototype

```
const FDateTime & FOneSkyLocalizationServiceState::GetTimeStamp() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152358)

<a id="sym-152374"></a>

## FOneSkyLocalizationServiceState::IsCurrent

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 57 · prototype

```
bool FOneSkyLocalizationServiceState::IsCurrent() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152359)

<a id="sym-152375"></a>

## FOneSkyLocalizationServiceState::IsKnownToLocalizationService

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 58 · prototype

```
bool FOneSkyLocalizationServiceState::IsKnownToLocalizationService() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152360)

<a id="sym-152376"></a>

## FOneSkyLocalizationServiceState::IsUnknown

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 59 · prototype

```
bool FOneSkyLocalizationServiceState::IsUnknown() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152362)

<a id="sym-152377"></a>

## FOneSkyLocalizationServiceState::CanEdit

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 60 · prototype

```
bool FOneSkyLocalizationServiceState::CanEdit() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152361)

<a id="sym-152378"></a>

## FOneSkyLocalizationServiceState::IsModified

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 61 · prototype

```
bool FOneSkyLocalizationServiceState::IsModified() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152363)

<a id="sym-152379"></a>

## FOneSkyLocalizationServiceState::GetTranslationIdentifier

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 62 · function

```
const FLocalizationServiceTranslationIdentifier & FOneSkyLocalizationServiceState::GetTranslationIdentifier() const
```

Границы Ctags · строки 62–65

```
64 Возвращает TranslationId
```

<a id="sym-152380"></a>

## FOneSkyLocalizationServiceState::GetState

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 68 · function

```
EOneSkyState::Type FOneSkyLocalizationServiceState::GetState() const
```

AST · строки 68–71

```
70 Возвращает State
```

<a id="sym-152381"></a>

## FOneSkyLocalizationServiceState::SetState

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 74 · function

```
void FOneSkyLocalizationServiceState::SetState(EOneSkyState::Type InState)
```

Выполняет присваивание State из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в State значение InState
```

<a id="sym-152382"></a>

## FOneSkyLocalizationServiceState::SetTranslation

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 80 · function

```
void FOneSkyLocalizationServiceState::SetTranslation(const FString & InTranslation)
```

Выполняет присваивание Translation из InTranslation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в Translation значение InTranslation
```

<a id="sym-152383"></a>

## FOneSkyLocalizationServiceState::GetTranslationString

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/Private/OneSkyLocalizationServiceState.h, строка 85 · function

```
const FString & FOneSkyLocalizationServiceState::GetTranslationString() const
```

Границы Ctags · строки 85–88

```
87 Возвращает Translation
```

<a id="sym-152384"></a>

## IPerforceSourceControlWorker::RegisterWorkers

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/IPerforceSourceControlWorker.h, строка 12 · prototype

```
void IPerforceSourceControlWorker::RegisterWorkers()
```

[Разбор связанной реализации](symbols-0153.md#sym-152574)

<a id="sym-152385"></a>

## IPerforceSourceControlWorker::CreateWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/IPerforceSourceControlWorker.h, строка 13 · prototype

```
TSharedPtr<class IPerforceSourceControlWorker,ESPMode::ThreadSafe> IPerforceSourceControlWorker::CreateWorker(const FName & OperationName,FPerforceSourceControlProvider & SCCProvider)
```

[Разбор связанной реализации](symbols-0153.md#sym-152575)

<a id="sym-152386"></a>

## IPerforceSourceControlWorker::IPerforceSourceControlWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/IPerforceSourceControlWorker.h, строка 16 · function

```
IPerforceSourceControlWorker::IPerforceSourceControlWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 16–20

```
17 Инициализирует — : SourceControlProvider(InSourceControlProvider)
18 Пустое тело функции.
```

<a id="sym-152387"></a>

## IPerforceSourceControlWorker::~IPerforceSourceControlWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/IPerforceSourceControlWorker.h, строка 22 · prototype

```
IPerforceSourceControlWorker::~IPerforceSourceControlWorker()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152388"></a>

## IPerforceSourceControlWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/IPerforceSourceControlWorker.h, строка 27 · prototype

```
FName IPerforceSourceControlWorker::GetName() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-152389"></a>

## IPerforceSourceControlWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/IPerforceSourceControlWorker.h, строка 32 · prototype

```
bool IPerforceSourceControlWorker::Execute(class FPerforceSourceControlCommand & InCommand)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-152390"></a>

## IPerforceSourceControlWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/IPerforceSourceControlWorker.h, строка 38 · prototype

```
bool IPerforceSourceControlWorker::UpdateStates() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-152391"></a>

## IPerforceSourceControlWorker::GetSCCProvider

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/IPerforceSourceControlWorker.h, строка 40 · function

```
FPerforceSourceControlProvider & IPerforceSourceControlWorker::GetSCCProvider() const
```

Границы Ctags · строки 40–43

```
42 Возвращает SourceControlProvider
```

<a id="sym-152392"></a>

## __anon806c791a0111::ENUM_CLASS_FLAGS

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 46 · prototype

```
__anon806c791a0111::ENUM_CLASS_FLAGS(EP4ClientUserFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-152393"></a>

## __anon806c791a0111::FP4DepotFile::FP4DepotFile

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 55 · prototype

```
__anon806c791a0111::FP4DepotFile::FP4DepotFile()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152394"></a>

## __anon806c791a0111::FP4DepotFile::~FP4DepotFile

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 56 · prototype

```
__anon806c791a0111::FP4DepotFile::~FP4DepotFile()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152395"></a>

## __anon806c791a0111::FP4DepotFile::Initialize

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 65 · function

```
void __anon806c791a0111::FP4DepotFile::Initialize(const FP4Record & Record)
```

AST · строки 65–77

```
67 Объявляет — const FString& SizeAsString = Record(TEXT("fileSize"));
68 Записывает в DepotFilePath значение Record(TEXT("depotFile"))
70 Если (!SizeAsString.IsEmpty() && !DepotFilePath.IsEmpty())
72   Объявляет — int64 FileSize = FCString::Atoi64(*SizeAsString);
74   Записывает в Data значение FUniqueBuffer::Alloc(FileSize)
75   Записывает в Offset значение 0
```

<a id="sym-152396"></a>

## __anon806c791a0111::FP4DepotFile::IsValid

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 80 · function

```
bool __anon806c791a0111::FP4DepotFile::IsValid() const
```

AST · строки 80–83

```
82 Возвращает !Data.IsNull()
```

<a id="sym-152397"></a>

## __anon806c791a0111::FP4DepotFile::IsFileComplete

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 86 · function

```
bool __anon806c791a0111::FP4DepotFile::IsFileComplete() const
```

AST · строки 86–89

```
88 Возвращает Offset == (int64)Data.GetSize()
```

<a id="sym-152398"></a>

## __anon806c791a0111::FP4DepotFile::GetRemainingBytes

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 92 · function

```
int64 __anon806c791a0111::FP4DepotFile::GetRemainingBytes() const
```

AST · строки 92–95

```
94 Возвращает (int64)Data.GetSize() - Offset
```

<a id="sym-152399"></a>

## __anon806c791a0111::FP4DepotFile::GetDepotPath

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 98 · function

```
const FString & __anon806c791a0111::FP4DepotFile::GetDepotPath() const
```

Границы Ctags · строки 98–101

```
100 Возвращает DepotFilePath
```

<a id="sym-152400"></a>

## __anon806c791a0111::FP4DepotFile::Release

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 108 · function

```
FSharedBuffer __anon806c791a0111::FP4DepotFile::Release()
```

AST · строки 108–115

```
110 Записывает в Offset значение INDEX_NONE
112 Вызывает DepotFilePath.Reset()
114 Возвращает Data.MoveToShared()
```

<a id="sym-152401"></a>

## __anon806c791a0111::FP4DepotFile::Reset

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 118 · function

```
void __anon806c791a0111::FP4DepotFile::Reset()
```

AST · строки 118–125

```
120 Записывает в Offset значение INDEX_NONE
122 Вызывает DepotFilePath.Reset()
124 Вызывает Data.Reset()
```

<a id="sym-152402"></a>

## __anon806c791a0111::FP4DepotFile::OnDataDownloaded

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 137 · function

```
bool __anon806c791a0111::FP4DepotFile::OnDataDownloaded(const char * DataPtr,int DataLength)
```

AST · строки 137–150

```
139 Если (DataLength <= GetRemainingBytes())
141   Вызывает FMemory::Memcpy((char*)Data.GetData() + Offset, DataPtr, DataLength)
142   Обновляет Offset операцией += с DataLength
144   Возвращает true
146 Иначе
148   Возвращает false
```

<a id="sym-152403"></a>

## FP4ClientUser::FP4ClientUser

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 170 · function

```
FP4ClientUser::FP4ClientUser(FP4RecordSet & InRecords,EP4ClientUserFlags InFlags,FSourceControlResultInfo & OutResultInfo)
```

AST · строки 170–177

```
171 Инициализирует — : ClientUser() , Flags(InFlags) , Records(InRecords) , ResultInfo(OutResultInfo)
175 Пустое тело функции.
```

<a id="sym-152404"></a>

## FP4ClientUser::OutputStat

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 180 · function

```
void FP4ClientUser::OutputStat(StrDict * VarList)
```

AST · строки 180–205

```
182 Объявляет — FP4Record Record;
183 Объявляет — StrRef Var, Value;
186 Цикл — for (int32 Index = 0; VarList->GetVar(Index, Var, Value); Index++)
188   Вызывает Record.Add(TO_TCHAR(Var.Text(), IsUnicodeServer()), TO_TCHAR(Value.Text(), IsUnicodeServer()))
191 Если (IsCollectingData())
193   Если (File.IsValid())
195     Объявляет — FText Message = FText::Format(LOCTEXT("P4Client_GatheringUnfinished", "Started gathering depot file '{0}' before the previous file finished!"), FText::FromString(File.GetDepotPath()));
198     Вызывает ResultInfo.ErrorMessages.Add(MoveTemp(Message))
201   Вызывает File.Initialize(Record)
204 Вызывает Records.Add(Record)
```

<a id="sym-152405"></a>

## FP4ClientUser::OutputText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 208 · function

```
void FP4ClientUser::OutputText(const char * DataPtr,int DataLength)
```

AST · строки 208–236

```
210 Если (IsCollectingData())
212   Если (File.OnDataDownloaded(DataPtr, DataLength))
214     Если (File.IsFileComplete())
216       Вызывает Files.Add(File.Release())
219   Иначе
221     Объявляет — FText Message = FText::Format( LOCTEXT("P4Client_TextCollectionFailed", "Collecting text data requires {0} bytes but the buffer only has {1} bytes remaining: {2}"), DataLength, File.GetRemainingBytes(), FText::FromString(File.GetDepotPath()));
227     Вызывает ResultInfo.ErrorMessages.Add(MoveTemp(Message))
229     Вызывает File.Reset()
232 Иначе
234   Вызывает ClientUser::OutputText(DataPtr, DataLength)
```

<a id="sym-152406"></a>

## FP4ClientUser::OutputBinary

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 239 · function

```
void FP4ClientUser::OutputBinary(const char * DataPtr,int DataLength)
```

AST · строки 239–280

```
241 Если (IsCollectingData())
245   Если (DataLength == 0)
247     Если (File.IsFileComplete())
249       Вызывает Files.Add(File.Release())
251     Иначе
253       Объявляет — FText Message = FText::Format( LOCTEXT("P4Client_IncompleteFIle", "Collecting binary data completed but missing {0} bytes: {1}"), File.GetRemainingBytes(), FText::FromString(File.GetDepotPath()));
258       Вызывает ResultInfo.ErrorMessages.Add(MoveTemp(Message))
260       Вызывает File.Reset()
263   Иначе
263     Если (!File.OnDataDownloaded(DataPtr, DataLength))
265       Объявляет — FText Message = FText::Format( LOCTEXT("P4Client_BinaryCollectionFailed", "Collecting binary data requires {0} bytes but the buffer only has {1} bytes remaining: {2}"), DataLength, File.GetRemainingBytes(), FText::FromString(File.GetDepotPath()));
271       Вызывает ResultInfo.ErrorMessages.Add(MoveTemp(Message))
273       Вызывает File.Reset()
276 Иначе
278   Вызывает ClientUser::OutputText(DataPtr, DataLength)
```

<a id="sym-152407"></a>

## FP4ClientUser::Message

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 282 · function

```
void FP4ClientUser::Message(Error * err)
```

AST · строки 282–304

```
284 Объявляет — StrBuf Buffer;
285 Вызывает err->Fmt(Buffer, EF_PLAIN)
287 Объявляет — FString Message(TO_TCHAR(Buffer.Text(), IsUnicodeServer()));
291 Если (!Message.EndsWith(TEXT("\n")))
293   Вызывает Message.Append(TEXT("\n"))
296 Если (err->GetSeverity() <= ErrorSeverity::E_INFO)
298   Вызывает ResultInfo.InfoMessages.Add(FText::FromString(MoveTemp(Message)))
300 Иначе
302   Вызывает ResultInfo.ErrorMessages.Add(FText::FromString(MoveTemp(Message)))
```

<a id="sym-152408"></a>

## FP4ClientUser::OutputInfo

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 306 · function

```
void FP4ClientUser::OutputInfo(char Indent,const char * InInfo)
```

AST · строки 306–312

```
311 Вызывает ResultInfo.InfoMessages.Add(FText::FromString(FString(TO_TCHAR(InInfo, IsUnicodeServer()))))
```

<a id="sym-152409"></a>

## FP4ClientUser::OutputError

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 314 · function

```
void FP4ClientUser::OutputError(const char * errBuf)
```

AST · строки 314–323

```
322 Вызывает ResultInfo.ErrorMessages.Add(FText::FromString(FString(TO_TCHAR(errBuf, IsUnicodeServer()))))
```

<a id="sym-152410"></a>

## FP4ClientUser::IsUnicodeServer

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 325 · function

```
bool FP4ClientUser::IsUnicodeServer() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EP4ClientUserFlags::UnicodeServer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает EnumHasAnyFlags(Flags, EP4ClientUserFlags::UnicodeServer)
```

<a id="sym-152411"></a>

## FP4ClientUser::IsCollectingData

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 330 · function

```
bool FP4ClientUser::IsCollectingData() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EP4ClientUserFlags::CollectData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает EnumHasAnyFlags(Flags, EP4ClientUserFlags::CollectData)
```

<a id="sym-152412"></a>

## FP4ClientUser::ReleaseData

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 336 · function

```
TArray<FSharedBuffer> FP4ClientUser::ReleaseData()
```

Возвращает результат MoveTemp с аргументами Files. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает MoveTemp(Files)
```

<a id="sym-152413"></a>

## FP4CreateChangelistClientUser::FP4CreateChangelistClientUser

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 355 · function

```
FP4CreateChangelistClientUser::FP4CreateChangelistClientUser(FP4RecordSet & InRecords,EP4ClientUserFlags InFlags,FSourceControlResultInfo & OutResultInfo,const FText & InDescription,const TArray<FString> & InFiles,ClientApi & InP4Client)
```

AST · строки 355–361

```
356 Инициализирует — : FP4ClientUser(InRecords, InFlags, OutResultInfo) , Description(InDescription) , ChangelistNumber(0) , Files(InFiles) , P4Client(InP4Client)
361 Пустое тело функции.
```

<a id="sym-152414"></a>

## FP4CreateChangelistClientUser::Edit

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 364 · function

```
void FP4CreateChangelistClientUser::Edit(FileSys * f1,Error * e)
```

AST · строки 364–445

```
366 Объявляет — StrBuf ReadBuffer;
367 Вызывает f1->ReadFile(&ReadBuffer, e)
369 Объявляет — FString TemplateContents = TO_TCHAR(ReadBuffer.Value(), IsUnicodeServer());
370 Объявляет — TArray<FString> Lines;
371 Вызывает TemplateContents.ParseIntoArrayLines(Lines, false)
373 Объявляет — TStringBuilder<2048> FinalContents;
374 Объявляет — bool bFileSectionPresent= false;
376 Цикл — for (size_t i = 0; i < Lines.Num(); ++i)
378   Объявляет — const FString& Line = Lines[i];
381   Если (!Line.StartsWith(TEXT("#")))
384     Если (Line.StartsWith(TEXT("Description:")))
386       Операция — FinalContents << Line << TEXT("\n")
388       Объявляет — TArray<FString> DescLines;
389       Вызывает Description.ToString().ParseIntoArray(DescLines, TEXT("\n"), false)
390       Перебор — for (const FString& DescLine : DescLines)
392         Операция — FinalContents << TEXT("\t") << DescLine << TEXT("\n")
396       Операция — ++i
400     Иначе
400       Если (Line.StartsWith(TEXT("Files:")))
402         Записывает в bFileSectionPresent значение true
404         Если (Files.Num() != 0)
406           Операция — FinalContents << Line << TEXT("\n")
408           Перебор — for (const FString& FileName : Files)
410             Операция — FinalContents << TEXT("\t") << FileName << TEXT("\n")
413           Операция — FinalContents << TEXT("\n")
418         Тело цикла — do
420           Операция — ++i
418         Условие продолжения — (i < Lines.Num() && !Lines[i].IsEmpty())
424       Иначе
426         Операция — FinalContents << Line << TEXT("\n")
431 Если (!bFileSectionPresent && Files.Num() != 0)
433   Операция — FinalContents << TEXT("Files:\n")
435   Перебор — for (const FString& FileName : Files)
437     Операция — FinalContents << TEXT("\t") << FileName << TEXT("\n")
440   Операция — FinalContents << TEXT("\n")
443 Объявляет — StrBuf WriteBuffer(FROM_TCHAR(*FinalContents, IsUnicodeServer()));
444 Вызывает f1->WriteFile(&WriteBuffer, e)
```

<a id="sym-152415"></a>

## FP4CreateChangelistClientUser::Message

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 448 · function

```
void FP4CreateChangelistClientUser::Message(Error * err)
```

AST · строки 448–466

```
450 Если (err->GetSeverity() <= ErrorSeverity::E_INFO)
452   Объявляет — StrBuf Buffer;
453   Вызывает err->Fmt(Buffer, EF_PLAIN)
455   Объявляет — FString Message(TO_TCHAR(Buffer.Text(), IsUnicodeServer()));
457   Объявляет — const int32 ChangeTextLen = FCString::Strlen(TEXT("Change "));
458   Если (Message.StartsWith(TEXT("Change ")))
460     Записывает в ChangelistNumber значение FCString::Atoi(*Message + ChangeTextLen)
465 Вызывает FP4ClientUser::Message(err)
```

<a id="sym-152416"></a>

## FP4EditChangelistClientUser::FP4EditChangelistClientUser

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 478 · function

```
FP4EditChangelistClientUser::FP4EditChangelistClientUser(FP4RecordSet & OutRecords,EP4ClientUserFlags InFlags,FSourceControlResultInfo & OutResultInfo,const FText & InDescription,int32 InChangelistNumber,const FP4RecordSet & InRecords,ClientApi & InP4Client)
```

AST · строки 478–485

```
479 Инициализирует — : FP4ClientUser(OutRecords, InFlags, OutResultInfo) , Description(InDescription) , ChangelistNumber(InChangelistNumber) , P4Client(InP4Client) , PreviousRecords(InRecords)
484 Пустое тело функции.
```

<a id="sym-152417"></a>

## FP4EditChangelistClientUser::Message

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 488 · function

```
void FP4EditChangelistClientUser::Message(Error * err)
```

AST · строки 488–506

```
490 Если (err->GetSeverity() <= ErrorSeverity::E_INFO)
492   Объявляет — StrBuf Buffer;
493   Вызывает err->Fmt(Buffer, EF_PLAIN)
495   Объявляет — FString Message(TO_TCHAR(Buffer.Text(), IsUnicodeServer()));
497   Объявляет — const int32 ChangeTextLen = FCString::Strlen(TEXT("Change "));
498   Если (Message.StartsWith(TEXT("Change ")))
500     Записывает в ChangelistNumber значение FCString::Atoi(*Message + ChangeTextLen)
505 Вызывает FP4ClientUser::Message(err)
```

<a id="sym-152418"></a>

## FP4EditChangelistClientUser::InputData

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 509 · function

```
void FP4EditChangelistClientUser::InputData(StrBuf * OutBuffer,Error * OutError)
```

AST · строки 509–568

```
511 Объявляет — FString OutputDesc;
512 Объявляет — const FP4Record& Record = PreviousRecords[0];
514 Перебор — for (const auto& Field : Record)
517   Если (Field.Key == TEXT("Date") || Field.Key == TEXT("Type") || Field.Key == TEXT("specFormatted") || Field.Key == TEXT("func"))
522     Переходит к следующей итерации — continue;
524   Иначе
524     Если (Field.Key == TEXT("extraTag0"))
527       Выходит из ближайшего цикла или switch — break;
530   Если (Field.Key == TEXT("Description"))
533     Обновляет OutputDesc операцией += с TEXT("Description:\n")
535     Объявляет — TArray<FString> DescLines;
536     Вызывает Description.ToString().ParseIntoArray(DescLines, TEXT("\n"), false)
537     Перебор — for (const FString& DescLine : DescLines)
539       Обновляет OutputDesc операцией += с TEXT("\t")
540       Обновляет OutputDesc операцией += с DescLine
541       Обновляет OutputDesc операцией += с TEXT("\n")
544     Обновляет OutputDesc операцией += с TEXT("\n")
546   Иначе
546     Если (Field.Key.Contains(TEXT("Files")))
548       Если (Field.Key == TEXT("Files0"))
550         Обновляет OutputDesc операцией += с TEXT("Files:\n")
553       Обновляет OutputDesc операцией += с TEXT("\t")
554       Обновляет OutputDesc операцией += с Field.Value
555       Обновляет OutputDesc операцией += с TEXT("\n\n")
557     Иначе
560       Обновляет OutputDesc операцией += с Field.Key
561       Обновляет OutputDesc операцией += с TEXT(":\t")
562       Обновляет OutputDesc операцией += с Field.Value
563       Обновляет OutputDesc операцией += с TEXT("\n\n")
567 Вызывает OutBuffer->Append(FROM_TCHAR(*OutputDesc, IsUnicodeServer()))
```

<a id="sym-152419"></a>

## FP4CommandWithStdInputClientUser::FP4CommandWithStdInputClientUser

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 580 · function

```
FP4CommandWithStdInputClientUser::FP4CommandWithStdInputClientUser(FStringView InStdInput,FP4RecordSet & InRecords,EP4ClientUserFlags InFlags,FSourceControlResultInfo & OutResultInfo,ClientApi & InP4Client)
```

AST · строки 580–585

```
581 Инициализирует — : FP4ClientUser(InRecords, InFlags, OutResultInfo) , P4Client(InP4Client) , StdInput(InStdInput)
584 Пустое тело функции.
```

<a id="sym-152420"></a>

## FP4CommandWithStdInputClientUser::InputData

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 588 · function

```
void FP4CommandWithStdInputClientUser::InputData(StrBuf * OutBuffer,Error * OutError)
```

AST · строки 588–591

```
590 Вызывает OutBuffer->Append(FROM_TCHAR(*StdInput, IsUnicodeServer()))
```

<a id="sym-152421"></a>

## FP4LoginClientUser::FP4LoginClientUser

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 602 · function

```
FP4LoginClientUser::FP4LoginClientUser(const FString & InPassword,FP4RecordSet & InRecords,EP4ClientUserFlags InFlags,FSourceControlResultInfo & OutResultInfo)
```

AST · строки 602–606

```
603 Инициализирует — : FP4ClientUser(InRecords, InFlags, OutResultInfo) , Password(InPassword)
605 Пустое тело функции.
```

<a id="sym-152422"></a>

## FP4LoginClientUser::Prompt

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 609 · function

```
void FP4LoginClientUser::Prompt(const StrPtr & InMessage,StrBuf & OutPrompt,int NoEcho,Error * InError)
```

AST · строки 609–612

```
611 Вызывает OutPrompt.Set(FROM_TCHAR(*Password, IsUnicodeServer()))
```

<a id="sym-152423"></a>

## FP4KeepAlive::FP4KeepAlive

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 622 · function

```
FP4KeepAlive::FP4KeepAlive(FOnIsCancelled InIsCancelled)
```

AST · строки 622–625

```
623 Инициализирует — : IsCancelled(InIsCancelled)
624 Пустое тело функции.
```

<a id="sym-152424"></a>

## FP4KeepAlive::IsAlive

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 628 · function

```
int FP4KeepAlive::IsAlive()
```

AST · строки 628–636

```
630 Если (IsCancelled.IsBound() && IsCancelled.Execute())
632   Возвращает 0
635 Возвращает 1
```

<a id="sym-152425"></a>

## TestLoginConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 641 · function

```
bool TestLoginConnection(ClientApi & P4Client,bool bIsUnicodeServer,TArray<FText> & OutErrorMessages)
```

AST · строки 641–660

```
643 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforce::TestLoginConnection)
645 Вызывает OutErrorMessages.Reset()
647 Объявляет — FSourceControlResultInfo ResultInfo;
648 Объявляет — FP4RecordSet Records;
649 Объявляет — EP4ClientUserFlags Flags = bIsUnicodeServer ? EP4ClientUserFlags::UnicodeServer : EP4ClientUserFlags::None;
650 Объявляет — FP4ClientUser User(Records, Flags, ResultInfo);
652 Объявляет — const char* ArgV[] = { "-s" };
654 Вызывает P4Client.SetArgv(1, const_cast<char* const*>(ArgV))
655 Вызывает P4Client.Run("login", &User)
657 Записывает в OutErrorMessages значение MoveTemp(ResultInfo.ErrorMessages)
659 Возвращает OutErrorMessages.IsEmpty()
```

<a id="sym-152426"></a>

## TestClientConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 666 · function

```
bool TestClientConnection(ClientApi & P4Client,const FString & ClientSpecName,bool bIsUnicodeServer,TArray<FText> & OutErrorMessages)
```

AST · строки 666–709

```
668 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforce::TestClientConnection)
670 Вызывает OutErrorMessages.Reset()
672 Объявляет — FSourceControlResultInfo ResultInfo;
673 Объявляет — FP4RecordSet Records;
674 Объявляет — EP4ClientUserFlags Flags = bIsUnicodeServer ? EP4ClientUserFlags::UnicodeServer : EP4ClientUserFlags::None;
675 Объявляет — FP4ClientUser User(Records, Flags, ResultInfo);
677 Объявляет — UTF8CHAR* ClientSpecUTF8Name = nullptr;
678 Если (bIsUnicodeServer)
680   Объявляет — FTCHARToUTF8 UTF8String(*ClientSpecName);
681   Записывает в ClientSpecUTF8Name значение new UTF8CHAR[UTF8String.Length() + 1]
682   Вызывает FMemory::Memcpy(ClientSpecUTF8Name, UTF8String.Get(), UTF8String.Length() + 1)
684 Иначе
686   Записывает в ClientSpecUTF8Name значение new UTF8CHAR[ClientSpecName.Len() + 1]
687   Вызывает FMemory::Memcpy(ClientSpecUTF8Name, TCHAR_TO_ANSI(*ClientSpecName), ClientSpecName.Len() + 1)
690 Объявляет — const char *ArgV[] = { "-o", (char*)ClientSpecUTF8Name };
692 Вызывает P4Client.SetArgv(2, const_cast<char*const*>(ArgV))
693 Вызывает P4Client.Run("client", &User)
696 Операция — delete [] ClientSpecUTF8Name
698 Записывает в OutErrorMessages значение MoveTemp(ResultInfo.ErrorMessages)
702 Объявляет — bool bConnectionOK = OutErrorMessages.Num() == 0 && Records.Num() > 0 && Records[0].Contains(TEXT("Update"));
703 Если (!bConnectionOK && OutErrorMessages.Num() == 0)
705   Вызывает OutErrorMessages.Add(LOCTEXT("InvalidWorkspace", "Invalid Workspace"))
708 Возвращает bConnectionOK
```

<a id="sym-152427"></a>

## CheckUnicodeStatus

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 711 · function

```
bool CheckUnicodeStatus(ClientApi & P4Client,bool & bIsUnicodeServer,TArray<FText> & OutErrorMessages)
```

AST · строки 711–735

```
713 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforce::CheckUnicodeStatus)
715 Вызывает OutErrorMessages.Reset()
717 Объявляет — FSourceControlResultInfo ResultInfo;
718 Объявляет — FP4RecordSet Records;
719 Объявляет — FP4ClientUser User(Records, EP4ClientUserFlags::None, ResultInfo);
721 Вызывает P4Client.Run("info", &User)
723 Записывает в OutErrorMessages значение MoveTemp(ResultInfo.ErrorMessages)
725 Если (Records.Num() > 0)
727   Записывает в bIsUnicodeServer значение Records[0].Find(TEXT("unicode")) != nullptr
729 Иначе
731   Записывает в bIsUnicodeServer значение false
734 Возвращает OutErrorMessages.Num() == 0
```

<a id="sym-152428"></a>

## FinalizeErrors

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 737 · function

```
void FinalizeErrors(const FPerforceSourceControlProvider & SCCProvider,const FPerforceConnectionInfo & Settings,ISourceControlProvider::FInitResult::FConnectionErrors & OutConnectionErrors)
```

AST · строки 737–778

```
739 Если (OutConnectionErrors.AdditionalErrors.IsEmpty())
741   Вызывает OutConnectionErrors.AdditionalErrors.Add(LOCTEXT("P4_UnknownError", "Unknown error"))
743 Иначе
747   Перебор — for (FText& MsgText : OutConnectionErrors.AdditionalErrors)
749     Объявляет — const FString Msg = MsgText.ToString();
750     Если (!Msg.IsEmpty() && FChar::IsWhitespace(Msg[Msg.Len() - 1]))
752       Записывает в MsgText значение FText::FromString(Msg.TrimEnd())
759 Объявляет — TArray<FText> Components;
760 Вызывает Components.Add(FText::Format(LOCTEXT("P4_OwningSystem", "OwningSystem={0}"), FText::FromString(SCCProvider.GetOwnerName())))
762 Если (!Settings.Port.IsEmpty())
764   Вызывает Components.Add(FText::Format(LOCTEXT("P4_Port", "Port={0}"), FText::FromString(Settings.Port)))
767 Если (!Settings.UserName.IsEmpty())
769   Вызывает Components.Add(FText::Format(LOCTEXT("P4_User", "User={0}"), FText::FromString(Settings.UserName)))
772 Если (!Settings.Workspace.IsEmpty())
774   Вызывает Components.Add(FText::Format(LOCTEXT("P4_ClientSpec", "ClientSpec={0}"), FText::FromString(Settings.Workspace)))
777 Вызывает OutConnectionErrors.AdditionalErrors.Add(FText::Join(LOCTEXT("P4_Delim", ", "), Components))
```

<a id="sym-152429"></a>

## FPerforceConnection::FPerforceConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 780 · function

```
FPerforceConnection::FPerforceConnection(const FPerforceConnectionInfo & InConnectionInfo,FPerforceSourceControlProvider & InSCCProvider,FSourceControlResultInfo * OutResultInfo)
```

AST · строки 780–787

```
781 Инициализирует — : bEstablishedConnection(false) , bIsUnicode(false) , LatestCommunicateTime(0.0) , SCCProvider(InSCCProvider)
786 Вызывает EstablishConnection(InConnectionInfo, OutResultInfo)
```

<a id="sym-152430"></a>

## FPerforceConnection::~FPerforceConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 789 · function

```
FPerforceConnection::~FPerforceConnection()
```

Передаёт управление Disconnect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 789–792

```
791 Вызывает Disconnect()
```

<a id="sym-152431"></a>

## FPerforceConnection::AutoDetectWorkspace

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 794 · function

```
bool FPerforceConnection::AutoDetectWorkspace(const FPerforceConnectionInfo & InConnectionInfo,FPerforceSourceControlProvider & SCCProvider,FString & OutWorkspaceName,TArray<FText> & OutErrorMessages)
```

AST · строки 794–852

```
798 Вызывает OutErrorMessages.Reset()
800 Объявляет — FPerforceConnection Connection(InConnectionInfo, SCCProvider, nullptr);
801 Объявляет — TArray<FString> ClientSpecList;
802 Объявляет — FSourceControlResultInfo ResultInfo;
804 Вызывает Connection.GetProjectWorkspaces(InConnectionInfo, FOnIsCancelled(), ClientSpecList, ResultInfo)
806 Записывает в OutErrorMessages значение MoveTemp(ResultInfo.ErrorMessages)
808 Если (!OutErrorMessages.IsEmpty())
810   Возвращает false
813 Если (ClientSpecList.Num() == 1)
815   Записывает в OutWorkspaceName значение ClientSpecList[0]
817   Объявляет — FTSMessageLog SourceControlLog("SourceControl");
819   Объявляет — FFormatNamedArguments Arguments;
820   Вызывает Arguments.Add( TEXT("WorkspaceName"), FText::FromString(OutWorkspaceName) )
822   Вызывает SourceControlLog.Info(FText::Format(LOCTEXT("ClientSpecAutoDetect", "Auto-detected Perforce client spec: '{WorkspaceName}'"), Arguments))
824   Возвращает true
826 Иначе
826   Если (ClientSpecList.Num() > 0)
828     Объявляет — FTSMessageLog SourceControlLog("SourceControl");
829     Вызывает SourceControlLog.Warning(LOCTEXT("AmbiguousClientSpecLine1", "Revision Control unable to auto-login due to ambiguous client specs"))
830     Вызывает SourceControlLog.Warning(LOCTEXT("AmbiguousClientSpecLine2", "  Please select a client spec in the Perforce settings dialog"))
831     Вызывает SourceControlLog.Warning(LOCTEXT("AmbiguousClientSpecLine3", "  If you are unable to work with revision control, consider checking out the files by hand temporarily"))
834     Вызывает SourceControlLog.Info(LOCTEXT("AmbiguousClientSpecListTitle", "Ambiguous client specs..."))
835     Цикл — for (int32 Index = 0; Index < ClientSpecList.Num(); Index++)
837       Объявляет — FFormatNamedArguments Arguments;
838       Вызывает Arguments.Add( TEXT("ClientSpecName"), FText::FromString(ClientSpecList[Index]) )
839       Вызывает SourceControlLog.Info(FText::Format(LOCTEXT("AmbiguousClientSpecListItem", "...{ClientSpecName}"), Arguments))
842     Возвращает false
844   Иначе
847     Объявляет — FTSMessageLog SourceControlLog("SourceControl");
848     Вызывает SourceControlLog.Warning(LOCTEXT("NoClientSpec", "Revision Control unable to auto-login as no client specs were found"))
850     Возвращает false
```

<a id="sym-152432"></a>

## FPerforceConnection::Login

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 854 · function

```
bool FPerforceConnection::Login(const FPerforceConnectionInfo & InConnectionInfo)
```

AST · строки 854–875

```
856 Объявляет — FSourceControlResultInfo ResultInfo;
858 Объявляет — FP4RecordSet Records;
859 Объявляет — FP4LoginClientUser User(InConnectionInfo.Password, Records, EP4ClientUserFlags::None, ResultInfo);
861 Объявляет — const char *ArgV[] = { "-a" };
862 Вызывает P4Client.SetArgv(1, const_cast<char*const*>(ArgV))
863 Вызывает P4Client.Run("login", &User)
865 Если (ResultInfo.HasErrors())
867   Вызывает UE_LOGF(LogSourceControl, Error, "Login failed")
868   Перебор — for (const FText& ErrorMessage : ResultInfo.ErrorMessages)
870     Вызывает UE_LOGF(LogSourceControl, Error, "%ls", *ErrorMessage.ToString())
874 Возвращает !ResultInfo.HasErrors()
```

<a id="sym-152433"></a>

## EnsureValidConnectionInternal

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 877 · function

```
bool EnsureValidConnectionInternal(const FPerforceConnectionInfo & InSettings,FPerforceSourceControlProvider & SCCProvider,EConnectionOptions Options,FPerforceConnectionInfo & OutSettings,ISourceControlProvider::FInitResult::FConnectionErrors & OutConnectionErrors)
```

AST · строки 877–1004

```
880 Объявляет — const bool bRequireWorkspace = !EnumHasAllFlags(Options, EConnectionOptions::WorkspaceOptional);
882 Объявляет — ClientApi TestP4;
883 Вызывает TestP4.SetProg("UE")
884 Вызывает TestP4.SetProtocol("tag", "")
885 Вызывает TestP4.SetProtocol("enableStreams", "")
887 Если (!InSettings.Port.IsEmpty())
889   Вызывает TestP4.SetPort(TCHAR_TO_ANSI(*InSettings.Port))
892 Если (!InSettings.HostOverride.IsEmpty())
894   Вызывает TestP4.SetHost(TCHAR_TO_ANSI(*InSettings.HostOverride))
897 Объявляет — Error P4Error;
898 Вызывает TestP4.Init(&P4Error)
900 Объявляет — const bool bConnectionResult = !P4Error.Test();
903 Записывает в OutSettings.Port значение UTF8_TO_TCHAR(TestP4.GetPort().Text())
905 Если (!bConnectionResult)
907   Записывает в OutConnectionErrors.ErrorMessage значение LOCTEXT("P4_FailedToConnect", "P4ERROR: Failed to connect to revision control server.")
909   Объявляет — StrBuf ErrorMessage;
910   Вызывает P4Error.Fmt(&ErrorMessage)
912   Вызывает OutConnectionErrors.AdditionalErrors.Add(FText::FromString(UTF8_TO_TCHAR(ErrorMessage.Text())))
913   Возвращает false
916 Объявляет — bool bIsUnicodeServer = false;
917 Если (!CheckUnicodeStatus(TestP4, bIsUnicodeServer, OutConnectionErrors.AdditionalErrors))
919   Записывает в OutConnectionErrors.ErrorMessage значение LOCTEXT("P4ErrorConnection_CouldNotDetermineUnicodeStatus", "P4ERROR: Could not determine server unicode status.")
920   Возвращает false
923 Если (bIsUnicodeServer)
926   Вызывает TestP4.SetTrans(CharSetApi::UTF_8)
930 Вызывает TestP4.SetCwd(FROM_TCHAR(*FPaths::RootDir(), bIsUnicodeServer))
931 Вызывает TestP4.SetUser(FROM_TCHAR(*InSettings.UserName, bIsUnicodeServer))
932 Вызывает TestP4.SetClient(FROM_TCHAR(*InSettings.Workspace, bIsUnicodeServer))
933 Вызывает TestP4.SetPassword(FROM_TCHAR(*InSettings.Ticket, bIsUnicodeServer))
935 Объявляет — const bool LogInResult = TestLoginConnection(TestP4, bIsUnicodeServer, OutConnectionErrors.AdditionalErrors);
937 Записывает в OutSettings.UserName значение TO_TCHAR(TestP4.GetUser().Text(), bIsUnicodeServer)
939 Если (!LogInResult)
941   Записывает в OutConnectionErrors.ErrorMessage значение LOCTEXT("P4_InvalidToken", "Unable to log into revision control server")
942   Возвращает false
946 Если (bRequireWorkspace)
948   Объявляет — FString ClientSpecName = InSettings.Workspace;
949   Если (ClientSpecName.IsEmpty())
951     Объявляет — FPerforceConnectionInfo AutoCredentials = InSettings;
952     Записывает в AutoCredentials.Port значение OutSettings.Port
953     Записывает в AutoCredentials.UserName значение OutSettings.UserName
956     Если (!FPerforceConnection::AutoDetectWorkspace(AutoCredentials, SCCProvider, ClientSpecName, OutConnectionErrors.AdditionalErrors))
958       Возвращает false
961     Вызывает TestP4.SetClient(FROM_TCHAR(*ClientSpecName, bIsUnicodeServer))
966   Объявляет — const bool bValidClientSpec = TestClientConnection(TestP4, ClientSpecName, bIsUnicodeServer, OutConnectionErrors.AdditionalErrors);
968   Записывает в OutSettings.Workspace значение TO_TCHAR(TestP4.GetClient().Text(), bIsUnicodeServer)
969   Если (!bValidClientSpec)
971     Записывает в OutConnectionErrors.ErrorMessage значение LOCTEXT("P4ErrorConnection_InvalidWorkspace", "Invalid workspace")
972     Возвращает false
977   Если (InSettings.Workspace.IsEmpty() && OutSettings.Workspace == TO_TCHAR(TestP4.GetHost().Text(), bIsUnicodeServer))
979     Записывает в OutConnectionErrors.ErrorMessage значение LOCTEXT("P4ErrorConnection_MissingWorkspace", "Missing workspace")
980     Вызывает OutConnectionErrors.AdditionalErrors.Add(LOCTEXT("P4ErrorConnection_NoWorkspaceFound", "No workspace was found for the current user"))
981     Возвращает false
984 Иначе
986   Записывает в OutSettings.Workspace значение InSettings.Workspace
990 Вызывает TestP4.Final(&P4Error)
992 Если (P4Error.Test())
994   Записывает в OutConnectionErrors.ErrorMessage значение LOCTEXT("P4_FailedDisconnect", "P4ERROR: Failed to disconnect from revision control server.")
996   Объявляет — StrBuf ErrorMessage;
997   Вызывает P4Error.Fmt(&ErrorMessage)
999   Вызывает OutConnectionErrors.AdditionalErrors.Add(FText::FromString(TO_TCHAR(ErrorMessage.Text(), bIsUnicodeServer)))
1000   Возвращает false
1003 Возвращает true
```

<a id="sym-152434"></a>

## FPerforceConnection::EnsureValidConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1006 · function

```
bool FPerforceConnection::EnsureValidConnection(const FPerforceConnectionInfo & InSettings,FPerforceSourceControlProvider & SCCProvider,EConnectionOptions Options,FPerforceConnectionInfo & OutSettings,ISourceControlProvider::FInitResult::FConnectionErrors & OutConnectionErrors)
```

AST · строки 1006–1032

```
1009 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceConnection::EnsureValidConnection)
1011 Объявляет — bool bResult = EnsureValidConnectionInternal(InSettings, SCCProvider, Options, OutSettings, OutConnectionErrors);
1013 Если (!bResult)
1015   Вызывает FinalizeErrors(SCCProvider, OutSettings, OutConnectionErrors)
1017   Если (!EnumHasAllFlags(Options, EConnectionOptions::SuppressErrorLogging))
1019     Объявляет — FTSMessageLog SourceControlLog("SourceControl");
1021     Вызывает SourceControlLog.Error(OutConnectionErrors.ErrorMessage)
1022     Перебор — for (const FText& ErrorMsg : OutConnectionErrors.AdditionalErrors)
1024       Вызывает SourceControlLog.Error(ErrorMsg)
1028   Вызывает SCCProvider.SetLastErrors(OutConnectionErrors.AdditionalErrors)
1031 Возвращает bResult
```

<a id="sym-152435"></a>

## FPerforceConnection::GetWorkspaces

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1034 · function

```
bool FPerforceConnection::GetWorkspaces(const FPerforceConnectionInfo & InConnectionInfo,FOnIsCancelled InOnIsCancelled,TArray<FScWorkspaceInfo> & OutWorkspaceInfos,FSourceControlResultInfo & OutResultInfo)
```

AST с фрагментами · строки 1034–1095

```
1036 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceConnection::GetWorkspaces)
1038 Если (bEstablishedConnection)
1040   Объявляет — TArray<FString> Params;
1041   Объявляет — bool bAllowWildHosts = !GIsBuildMachine;
1042   Вызывает Params.Add(TEXT("-u"))
1043   Вызывает Params.Add(InConnectionInfo.UserName)
1045   Объявляет — FP4RecordSet Records;
1046   Объявляет — bool bConnectionDropped = false;
1047   Объявляет — bool bCommandOK = RunCommand(TEXT("clients"), Params, Records, OutResultInfo, InOnIsCancelled, bConnectionDropped);
1049   Если (bCommandOK)
1051     Объявляет — FString LocalHostName = InConnectionInfo.HostOverride;
1052     Если (LocalHostName.Len() == 0)
1055       Записывает в LocalHostName значение FPlatformMisc::GetEnvironmentVariable(TEXT("P4HOST"))
1058     Если (LocalHostName.Len() == 0)
1061       Записывает в LocalHostName значение FString(FPlatformProcess::ComputerName()).ToLower()
1063     Иначе
1065       Записывает в LocalHostName значение LocalHostName.ToLower()
1068     Перебор — for (const FP4Record& ClientRecord : Records)
1070       Объявляет — const FString& ClientName = ClientRecord(TEXT("client"));
1071       Объявляет — const FString& HostName = ClientRecord(TEXT("Host"));
1072       Объявляет — const FString& RootDir = ClientRecord(TEXT("Root"));
1075       Объявляет — bool bHostNameMatches = (LocalHostName == HostName.ToLower());
1076       Объявляет — bool bHostNameWild = (HostName.Len() == 0);
1078       Если (bHostNameMatches || (bHostNameWild && bAllowWildHosts))
1080         Объявляет — FScWorkspaceInfo& WorkspaceInfo = OutWorkspaceInfos.Emplace_GetRef();
1081         Записывает в WorkspaceInfo.Name значение ClientName
1082         Записывает в WorkspaceInfo.RootDir значение RootDir
1084       Иначе
1086         Вызывает UE_LOGF(LogSourceControl, Verbose, " %ls client specs rejected due to host name mismatch (%ls)", *ClientName, *HostName)
1091   Возвращает bCommandOK
1094 Возвращает false
```

<a id="sym-152436"></a>

## FPerforceConnection::GetProjectWorkspaces

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1097 · function

```
bool FPerforceConnection::GetProjectWorkspaces(const FPerforceConnectionInfo & InConnectionInfo,FOnIsCancelled InOnIsCancelled,TArray<FString> & OutWorkspaceNames,FSourceControlResultInfo & OutResultInfo)
```

AST · строки 1097–1132

```
1099 Объявляет — TArray<FScWorkspaceInfo> WorkspaceInfos;
1100 Если (GetWorkspaces(InConnectionInfo, MoveTemp(InOnIsCancelled), WorkspaceInfos, OutResultInfo))
1102   Объявляет — FString ProjectDir = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ISourceControlModule::Get().GetSourceControlProjectDir()).ToLower();
1103   Записывает в ProjectDir значение ProjectDir.Replace(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
1105   Перебор — for (FScWorkspaceInfo& WorkspaceInfo : WorkspaceInfos)
1107     Вызывает WorkspaceInfo.RootDir.ReplaceInline(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
1111     Объявляет — const bool bIsNullClientRootPath = (WorkspaceInfo.RootDir == TEXT("null"));
1113     Если (!WorkspaceInfo.RootDir.EndsWith(TEXT("/")))
1115       Обновляет WorkspaceInfo.RootDir операцией += с TEXT("/")
1119     Если (bIsNullClientRootPath || FPathViews::IsParentPathOf(WorkspaceInfo.RootDir, ProjectDir))
1121       Вызывает OutWorkspaceNames.Emplace(MoveTemp(WorkspaceInfo.Name))
1123     Иначе
1125       Вызывает UE_LOGF(LogSourceControl, Verbose, " %ls client specs rejected due to root directory mismatch (%ls)", *WorkspaceInfo.Name, *WorkspaceInfo.RootDir)
1129   Возвращает true
1131 Возвращает false
```

<a id="sym-152437"></a>

## FPerforceConnection::IsValidConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1134 · function

```
bool FPerforceConnection::IsValidConnection()
```

AST · строки 1134–1137

```
1136 Возвращает bEstablishedConnection && !P4Client.Dropped()
```

<a id="sym-152438"></a>

## FPerforceConnection::IsIgnored

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1139 · function

```
bool FPerforceConnection::IsIgnored(const FString & InFile)
```

AST · строки 1139–1150

```
1141 Если (Ignore* P4Ignore = P4Client.GetIgnore())
1143   Объявляет — const StrPtr& IgnoreFile = P4Client.GetIgnoreFile();
1144   Объявляет — const StrBuf File(FROM_TCHAR(*InFile, bIsUnicode));
1146   Возвращает P4Ignore->Reject(File, IgnoreFile, nullptr) != 0
1149 Возвращает false
```

<a id="sym-152439"></a>

## FPerforceConnection::Disconnect

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1152 · function

```
void FPerforceConnection::Disconnect()
```

AST · строки 1152–1165

```
1154 Объявляет — Error P4Error;
1156 Вызывает P4Client.Final(&P4Error)
1158 Если (P4Error.Test())
1160   Объявляет — StrBuf ErrorMessage;
1161   Вызывает P4Error.Fmt(&ErrorMessage)
1162   Вызывает UE_LOGF(LogSourceControl, Error, "P4ERROR: Failed to disconnect from Server.")
1163   Вызывает UE_LOGF(LogSourceControl, Error, "%ls", TO_TCHAR(ErrorMessage.Text(), bIsUnicode))
```

<a id="sym-152440"></a>

## FPerforceConnection::GetLatestCommuncationTime

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1167 · function

```
double FPerforceConnection::GetLatestCommuncationTime() const
```

AST · строки 1167–1170

```
1169 Возвращает LatestCommunicateTime
```

<a id="sym-152441"></a>

## FPerforceConnection::RunCommand

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1172 · function

```
bool FPerforceConnection::RunCommand(const FString & InCommand,const TArray<FString> & InParameters,FP4RecordSet & OutRecordSet,TArray<FSharedBuffer> * OutData,FSourceControlResultInfo & OutResultInfo,FOnIsCancelled InIsCancelled,bool & OutConnectionDropped,ERunCommandFlags RunFlags)
```

AST с фрагментами · строки 1172–1280

```
1176 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("FPerforceConnection::RunCommand_%s"), *InCommand))
1178 Если (!bEstablishedConnection || bDebugBreakConnection)
1180   Возвращает false
1183 Объявляет — const bool bLogCommandDetails = !EnumHasAllFlags(RunFlags, ERunCommandFlags::DisableCommandLogging);
1185 Объявляет — FString FullCommand = InCommand;
1188 Объявляет — int32 ArgC = InParameters.Num();
1189 Объявляет — UTF8CHAR** ArgV = new UTF8CHAR*[ArgC];
1190 Цикл — for (int32 Index = 0; Index < ArgC; Index++)
1192   Если (bIsUnicode)
1194     Объявляет — FTCHARToUTF8 UTF8String(*InParameters[Index]);
1195     Записывает в ArgV[Index] значение new UTF8CHAR[UTF8String.Length() + 1]
1196     Вызывает FMemory::Memcpy(ArgV[Index], UTF8String.Get(), UTF8String.Length() + 1)
1198   Иначе
1200     Записывает в ArgV[Index] значение new UTF8CHAR[InParameters[Index].Len() + 1]
1201     Вызывает FMemory::Memcpy(ArgV[Index], TCHAR_TO_ANSI(*InParameters[Index]), InParameters[Index].Len() + 1)
1204   Если (bLogCommandDetails)
1206     Обновляет FullCommand операцией += с TEXT(" ")
1207     Обновляет FullCommand операцией += с InParameters[Index]
1211 Если (bLogCommandDetails)
1213   Вызывает UE_LOGF( LogSourceControl, Log, "Attempting 'p4 %ls'", *FullCommand )
1216 Объявляет — double SCCStartTime = FPlatformTime::Seconds();
1218 Вызывает P4Client.SetArgv(ArgC, (char**)ArgV)
1220 Объявляет — FP4KeepAlive KeepAlive(InIsCancelled);
1221 Вызывает P4Client.SetBreak(&KeepAlive)
1223 Вызывает OutRecordSet.Reset()
1225 Объявляет — EP4ClientUserFlags ClientUserFlags = EP4ClientUserFlags::None;
1226 Обновляет ClientUserFlags операцией |= с bIsUnicode ? EP4ClientUserFlags::UnicodeServer : EP4ClientUserFlags::None
1227 Обновляет ClientUserFlags операцией |= с OutData != nullptr ? EP4ClientUserFlags::CollectData : EP4ClientUserFlags::None
1229 Объявляет — FP4ClientUser User(OutRecordSet, ClientUserFlags, OutResultInfo);
1230 Если (EnumHasAllFlags(RunFlags, ERunCommandFlags::Quiet))
1232   Вызывает User.SetQuiet()
1235 Вызывает P4Client.Run(FROM_TCHAR(*InCommand, bIsUnicode), &User)
1236 Если ( P4Client.Dropped() )
1238   Записывает в OutConnectionDropped значение true
1241 Если (OutData != nullptr)
1243   Записывает в *OutData значение User.ReleaseData()
1246 Вызывает P4Client.SetBreak(nullptr)
1249 Цикл — for (int32 Index = 0; Index < ArgC; Index++)
1251   Операция — delete [] ArgV[Index]
1253 Операция — delete [] ArgV
1256 Если (InCommand != TEXT("info"))
1258   Вызывает SCCProvider.SetLastErrors(OutResultInfo.ErrorMessages)
1261 Если (bLogCommandDetails)
1263   Объявляет — const double ExecutionTime = FPlatformTime::Seconds() - SCCStartTime;
1264   Если (ExecutionTime >= 0.1)
1266     Вызывает UE_LOGF(LogSourceControl, Log, "P4 execution time: %0.4f seconds. Command: %ls", ExecutionTime, *FullCommand)
1268   Иначе
1270     Вызывает UE_LOGF(LogSourceControl, VeryVerbose, "P4 execution time: %0.4f seconds. Command: %ls", ExecutionTime, *FullCommand)
1274 Если (!OutConnectionDropped)
1276   Записывает в LatestCommunicateTime значение FPlatformTime::Seconds()
1279 Возвращает OutRecordSet.Num() > 0
```

<a id="sym-152442"></a>

## FPerforceConnection::CreatePendingChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1282 · function

```
int32 FPerforceConnection::CreatePendingChangelist(const FText & Description,const TArray<FString> & Files,FOnIsCancelled InIsCancelled,FSourceControlResultInfo & OutResultInfo)
```

AST · строки 1282–1297

```
1284 Объявляет — TArray<FString> Params;
1285 Объявляет — FP4RecordSet Records;
1286 Объявляет — EP4ClientUserFlags Flags = bIsUnicode ? EP4ClientUserFlags::UnicodeServer : EP4ClientUserFlags::None;
1288 Объявляет — FP4KeepAlive KeepAlive(InIsCancelled);
1289 Вызывает P4Client.SetBreak(&KeepAlive)
1291 Объявляет — FP4CreateChangelistClientUser User(Records, Flags, OutResultInfo, Description, Files, P4Client);
1292 Вызывает P4Client.Run("change", &User)
1294 Вызывает P4Client.SetBreak(nullptr)
1296 Возвращает User.ChangelistNumber
```

<a id="sym-152443"></a>

## FPerforceConnection::EditPendingChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1299 · function

```
int32 FPerforceConnection::EditPendingChangelist(const FText & NewDescription,int32 ChangelistNumber,FOnIsCancelled InIsCancelled,FSourceControlResultInfo & OutResultInfo)
```

AST · строки 1299–1338

```
1301 Объявляет — FP4RecordSet PreviousRecords;
1305 Объявляет — TArray<FString> Params;
1306 Объявляет — bool bConnectionDropped = false;
1307 Объявляет — const ERunCommandFlags RunFlags = ERunCommandFlags::DisableCommandLogging;
1309 Вызывает Params.Add(TEXT("-o"))
1311 Вызывает Params.Add(FString::Printf(TEXT("%d"), ChangelistNumber))
1313 Если (!RunCommand(TEXT("change"), Params, PreviousRecords, nullptr, OutResultInfo, InIsCancelled, bConnectionDropped, RunFlags))
1315   Возвращает 0
1321 Объявляет — TArray<FString> Params;
1322 Объявляет — FP4RecordSet Records;
1323 Объявляет — EP4ClientUserFlags Flags = bIsUnicode ? EP4ClientUserFlags::UnicodeServer : EP4ClientUserFlags::None;
1325 Объявляет — const char* ArgV[] = { "-i" };
1326 Вызывает P4Client.SetArgv(1, const_cast<char* const*>(ArgV))
1328 Объявляет — FP4KeepAlive KeepAlive(InIsCancelled);
1329 Вызывает P4Client.SetBreak(&KeepAlive)
1331 Объявляет — FP4EditChangelistClientUser User(Records, Flags, OutResultInfo, NewDescription, ChangelistNumber, PreviousRecords, P4Client);
1332 Вызывает P4Client.Run("change", &User)
1334 Вызывает P4Client.SetBreak(nullptr)
1336 Возвращает (!OutResultInfo.HasErrors() ? User.ChangelistNumber : 0)
```

<a id="sym-152444"></a>

## FPerforceConnection::CreateWorkspace

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1340 · function

```
bool FPerforceConnection::CreateWorkspace(FStringView WorkspaceSpec,FOnIsCancelled InIsCancelled,FSourceControlResultInfo & OutResultInfo)
```

AST · строки 1340–1364

```
1342 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceConnection::CreateWorkspace)
1344 Объявляет — TArray<FString> Params;
1345 Объявляет — FP4RecordSet Records;
1347 Объявляет — EP4ClientUserFlags Flags = bIsUnicode ? EP4ClientUserFlags::UnicodeServer : EP4ClientUserFlags::None;
1349 Объявляет — const char* ArgV[] = { "-i" };
1350 Вызывает P4Client.SetArgv(1, const_cast<char* const*>(ArgV))
1352 Объявляет — FP4KeepAlive KeepAlive(InIsCancelled);
1353 Вызывает P4Client.SetBreak(&KeepAlive)
1355 Объявляет — FP4CommandWithStdInputClientUser User(WorkspaceSpec, Records, Flags, OutResultInfo, P4Client);
1356 Вызывает User.SetQuiet()
1359 Вызывает P4Client.Run("client", &User)
1361 Вызывает P4Client.SetBreak(nullptr)
1363 Возвращает !OutResultInfo.HasErrors()
```

<a id="sym-152445"></a>

## FPerforceConnection::EstablishConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1366 · function

```
void FPerforceConnection::EstablishConnection(const FPerforceConnectionInfo & InConnectionInfo,FSourceControlResultInfo * OutResultInfo)
```

AST · строки 1366–1481

```
1368 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceConnection::EstablishConnection)
1371 Если ( InConnectionInfo.Port.IsEmpty() || InConnectionInfo.UserName.IsEmpty() )
1373   Завершает вызов без значения
1377 Записывает в bEstablishedConnection значение true
1379 Вызывает UE_LOGF(LogSourceControl, Verbose, "Attempting P4 connection: %ls/%ls", *InConnectionInfo.Port, *InConnectionInfo.UserName)
1381 Вызывает P4Client.SetProg("UE")
1382 Вызывает P4Client.SetProtocol("tag", "")
1383 Вызывает P4Client.SetProtocol("enableStreams", "")
1386 Вызывает P4Client.SetPort(TCHAR_TO_ANSI(*InConnectionInfo.Port))
1388 Объявляет — Error P4Error;
1389 Если (InConnectionInfo.HostOverride.Len() > 0)
1391   Вызывает UE_LOGF(LogSourceControl, Verbose, " ... overriding host")
1392   Вызывает P4Client.SetHost(TCHAR_TO_ANSI(*InConnectionInfo.HostOverride))
1395 Вызывает UE_LOGF(LogSourceControl, Verbose, " ... connecting")
1398 Вызывает P4Client.Init(&P4Error)
1401 Вызывает UE_LOGF(LogSourceControl, Verbose, " ... validating connection")
1402 Если (P4Error.Test())
1404   Записывает в bEstablishedConnection значение false
1405   Объявляет — StrBuf ErrorMessage;
1406   Вызывает P4Error.Fmt(&ErrorMessage)
1408   Если (OutResultInfo != nullptr)
1410     Вызывает OutResultInfo->ErrorMessages.Add(FText::FromString(TEXT("P4ERROR: Invalid connection to server.")))
1411     Вызывает OutResultInfo->ErrorMessages.Add(FText::FromString(ANSI_TO_TCHAR(ErrorMessage.Text())))
1413   Иначе
1415     Вызывает UE_LOGF(LogSourceControl, Error, "P4ERROR: Invalid connection to server.")
1416     Вызывает UE_LOGF(LogSourceControl, Error, "%ls", ANSI_TO_TCHAR(ErrorMessage.Text()))
1419 Иначе
1421   Объявляет — TArray<FString> Params;
1422   Объявляет — FSourceControlResultInfo DummyResultInfo;
1423   Объявляет — FP4RecordSet Records;
1424   Объявляет — bool bConnectionDropped = false;
1425   Объявляет — const ERunCommandFlags RunFlags = ERunCommandFlags::DisableCommandLogging;
1427   Вызывает UE_LOGF(LogSourceControl, Verbose, " ... checking unicode status")
1429   Если (RunCommand(TEXT("info"), Params, Records, nullptr, DummyResultInfo, FOnIsCancelled(), bConnectionDropped, RunFlags))
1432     Записывает в bIsUnicode значение Records[0].Find(TEXT("unicode")) != nullptr
1433     Если (bIsUnicode)
1435       Вызывает P4Client.SetTrans(CharSetApi::UTF_8)
1436       Вызывает UE_LOGF(LogSourceControl, Verbose, " server is unicode")
1440     Вызывает P4Client.SetUser(FROM_TCHAR(*InConnectionInfo.UserName, bIsUnicode))
1442     Если (InConnectionInfo.Ticket.Len() > 0)
1444       Вызывает P4Client.SetPassword(FROM_TCHAR(*InConnectionInfo.Ticket, bIsUnicode))
1446     Иначе
1446       Если (InConnectionInfo.Password.Len() > 0)
1448         Вызывает Login(InConnectionInfo)
1452     Если (InConnectionInfo.Workspace.Len())
1454       Вызывает P4Client.SetClient(FROM_TCHAR(*InConnectionInfo.Workspace, bIsUnicode))
1457     Вызывает P4Client.SetCwd(FROM_TCHAR(*FPaths::RootDir(), bIsUnicode))
1460     Вызывает UE_LOGF(LogSourceControl, Verbose, " ... getting info")
1461     Записывает в bConnectionDropped значение false
1462     Если (RunCommand(TEXT("info"), Params, Records, nullptr, DummyResultInfo, FOnIsCancelled(), bConnectionDropped, RunFlags))
1464       Вызывает UE_LOGF(LogSourceControl, Verbose, " ... getting clientroot")
1465       Записывает в ClientRoot значение Records[0](TEXT("clientRoot"))
1468       Если (ClientRoot != TEXT("null"))
1470         Вызывает FPaths::NormalizeFilename(ClientRoot)
1471         Вызывает FPaths::RemoveDuplicateSlashes(ClientRoot)
1473         Если (!ClientRoot.EndsWith(TEXT("/")))
1475           Вызывает ClientRoot.Append(TEXT("/"))
```

<a id="sym-152446"></a>

## FPerforceConnection::GetUser

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1483 · function

```
FString FPerforceConnection::GetUser()
```

AST · строки 1483–1493

```
1485 Если (bEstablishedConnection)
1487   Возвращает TO_TCHAR(P4Client.GetUser().Text(), bIsUnicode)
1489 Иначе
1491   Возвращает FString()
```

<a id="sym-152447"></a>

## FScopedPerforceConnection::FScopedPerforceConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1495 · function

```
FScopedPerforceConnection::FScopedPerforceConnection(FPerforceSourceControlCommand & InCommand)
```

AST · строки 1495–1506

```
1496 Инициализирует — : Connection(nullptr) , Concurrency(InCommand.Concurrency)
1499 Объявляет — FSourceControlResultInfo* ResultInfo = InCommand.Operation->ShouldLogErrors() ? nullptr : &InCommand.ResultInfo;
1501 Вызывает Initialize(InCommand.ConnectionInfo, InCommand.Worker->GetSCCProvider(), ResultInfo)
1502 Если (IsValid())
1504   Вызывает InCommand.MarkConnectionAsSuccessful()
```

<a id="sym-152448"></a>

## FScopedPerforceConnection::FScopedPerforceConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1508 · function

```
FScopedPerforceConnection::FScopedPerforceConnection(EConcurrency::Type InConcurrency,FPerforceSourceControlProvider & SCCProvider)
```

AST · строки 1508–1513

```
1509 Инициализирует — : Connection(nullptr) , Concurrency(InConcurrency)
1512 Вызывает Initialize(SCCProvider.AccessSettings().GetConnectionInfo(), SCCProvider, nullptr)
```

<a id="sym-152449"></a>

## FScopedPerforceConnection::Initialize

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1515 · function

```
void FScopedPerforceConnection::Initialize(const FPerforceConnectionInfo & InConnectionInfo,FPerforceSourceControlProvider & SCCProvider,FSourceControlResultInfo * OutResultInfo)
```

AST · строки 1515–1536

```
1517 Если (Concurrency == EConcurrency::Synchronous)
1521   Если (SCCProvider.EstablishPersistentConnection(OutResultInfo) )
1523     Записывает в Connection значение SCCProvider.GetPersistentConnection()
1526 Иначе
1530   Объявляет — FPerforceConnection* NewConnection = new FPerforceConnection(InConnectionInfo, SCCProvider, OutResultInfo);
1531   Если ( NewConnection->IsValidConnection() )
1533     Записывает в Connection значение NewConnection
```

<a id="sym-152450"></a>

## FScopedPerforceConnection::~FScopedPerforceConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.cpp, строка 1538 · function

```
FScopedPerforceConnection::~FScopedPerforceConnection()
```

AST · строки 1538–1551

```
1540 Если (Connection != nullptr)
1542   Если (Concurrency == EConcurrency::Asynchronous)
1545     Вызывает Connection->Disconnect()
1546     Операция — delete Connection
1549   Записывает в Connection значение nullptr
```

<a id="sym-152451"></a>

## FP4Record::~FP4Record

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 17 · prototype

```
FP4Record::~FP4Record()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152452"></a>

## FP4Record::operator ()

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 19 · function

```
const FString & FP4Record::operator ()(const FString & Key) const
```

Границы Ctags · строки 19–26

```
21 Если (const FString* Found = Find(Key))
23   Возвращает *Found
25 Возвращает EmptyStr
```

<a id="sym-152453"></a>

## FP4Record::operator ()

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 28 · function

```
const FString & FP4Record::operator ()(const TCHAR * Key) const
```

Границы Ctags · строки 28–35

```
30 Если (const FString* Found = FindByHash(FCrc::Strihash_DEPRECATED(Key), Key))
32   Возвращает *Found
34 Возвращает EmptyStr
```

<a id="sym-152454"></a>

## ENUM_CLASS_FLAGS

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 53 · prototype

```
ENUM_CLASS_FLAGS(EConnectionOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-152455"></a>

## ENUM_CLASS_FLAGS

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 65 · prototype

```
ENUM_CLASS_FLAGS(ERunCommandFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-152456"></a>

## FPerforceConnection::FPerforceConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 72 · prototype

```
FPerforceConnection::FPerforceConnection(const FPerforceConnectionInfo & InConnectionInfo,FPerforceSourceControlProvider & InSCCProvider,FSourceControlResultInfo * OutResultInfo)
```

[Разбор связанной реализации](symbols-0153.md#sym-152429)

Комментарий исходника

```
This constructor is strictly for internal questions to perforce (get client spec list, etc)
When OutResultInfo is set, errors encountered will be added to it and when not set (nullptr) errors will be logged immediately
```

<a id="sym-152457"></a>

## FPerforceConnection::~FPerforceConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 74 · prototype

```
FPerforceConnection::~FPerforceConnection()
```

[Разбор связанной реализации](symbols-0153.md#sym-152430)

Комментарий исходника

```
API Specific close of source control project
```

<a id="sym-152458"></a>

## FPerforceConnection::AutoDetectWorkspace

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 79 · prototype

```
bool FPerforceConnection::AutoDetectWorkspace(const FPerforceConnectionInfo & InConnectionInfo,FPerforceSourceControlProvider & SCCProvider,FString & OutWorkspaceName,TArray<FText> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0153.md#sym-152431)

Комментарий исходника

```
Attempts to automatically detect the workspace to use based on the working directory
```

<a id="sym-152459"></a>

## FPerforceConnection::EnsureValidConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 94 · prototype

```
bool FPerforceConnection::EnsureValidConnection(const FPerforceConnectionInfo & InSettings,FPerforceSourceControlProvider & SCCProvider,EConnectionOptions Options,FPerforceConnectionInfo & OutSettings,ISourceControlProvider::FInitResult::FConnectionErrors & OutConnectionErrors)
```

[Разбор связанной реализации](symbols-0153.md#sym-152434)

Комментарий исходника

```
Set up a connection to the server with the given credentials. The function can attempt to autodetect missing credentials or fix incorrect ones with
the final credentials being returned to the caller.

@param InSettings			The initial connection credentials.
@param SCCProvider			The provider that is setting up the connection.
@param Options				Used to specialize initialization behavior, @see EConnectionOptions.
@param OutSettings			The finalized connection credentials. If the connection failed then this will contain the credentials that were 
							used for the step that failed.
@param OutConnectionErrors	A collection of errors encountered.

@return - True if a valid connection was established, otherwise false.
```

<a id="sym-152460"></a>

## FPerforceConnection::GetWorkspaces

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 105 · prototype

```
bool FPerforceConnection::GetWorkspaces(const FPerforceConnectionInfo & InConnectionInfo,FOnIsCancelled InOnIsCancelled,TArray<FScWorkspaceInfo> & OutWorkspaceInfos,FSourceControlResultInfo & OutResultInfo)
```

[Разбор связанной реализации](symbols-0153.md#sym-152435)

Комментарий исходника

```
Get all Perforce workspaces for the current host
@param InConnectionInfo	Connection credentials
@param InOnIsCancelled	Delegate called to check for operation cancellation.
@param OutWorkspaceInfos	Workspace infos output.
@param OutErrorMessages	Any error messages output.
@return - True if successful
```

<a id="sym-152461"></a>

## FPerforceConnection::GetProjectWorkspaces

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 115 · prototype

```
bool FPerforceConnection::GetProjectWorkspaces(const FPerforceConnectionInfo & InConnectionInfo,FOnIsCancelled InOnIsCancelled,TArray<FString> & OutWorkspaceNames,FSourceControlResultInfo & OutResultInfo)
```

[Разбор связанной реализации](symbols-0153.md#sym-152436)

Комментарий исходника

```
Get Perforce workspaces under which of the current project is located
@param InConnectionInfo	Connection credentials
@param InOnIsCancelled	Delegate called to check for operation cancellation.
@param OutWorkspaceNames	Workspace names output.
@param OutErrorMessages	Any error messages output.
@return - True if successful
```

<a id="sym-152462"></a>

## FPerforceConnection::IsValidConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 118 · prototype

```
bool FPerforceConnection::IsValidConnection()
```

[Разбор связанной реализации](symbols-0153.md#sym-152437)

Комментарий исходника

```
Returns true if connection is currently active
```

<a id="sym-152463"></a>

## FPerforceConnection::IsIgnored

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 121 · prototype

```
bool FPerforceConnection::IsIgnored(const FString & InFile)
```

[Разбор связанной реализации](symbols-0153.md#sym-152438)

Комментарий исходника

```
Returns true if file is ignored through p4ignore
```

<a id="sym-152464"></a>

## FPerforceConnection::Disconnect

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 124 · prototype

```
void FPerforceConnection::Disconnect()
```

[Разбор связанной реализации](symbols-0153.md#sym-152439)

Комментарий исходника

```
If the connection is valid, disconnect from the server
```

<a id="sym-152465"></a>

## FPerforceConnection::GetLatestCommuncationTime

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 127 · prototype

```
double FPerforceConnection::GetLatestCommuncationTime() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152440)

Комментарий исходника

```
Returns the platform time of the last time the connection successfully communicated with the server
```

<a id="sym-152466"></a>

## FPerforceConnection::RunCommand

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 132 · function

```
bool FPerforceConnection::RunCommand(const FString & InCommand,const TArray<FString> & InParameters,FP4RecordSet & OutRecordSet,FSourceControlResultInfo & OutResultInfo,FOnIsCancelled InIsCancelled,bool & OutConnectionDropped)
```

Возвращает результат RunCommand с аргументами InCommand, InParameters, OutRecordSet, nullptr, OutResultInfo, InIsCancelled, OutConnectionDropped. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает RunCommand(InCommand, InParameters, OutRecordSet, nullptr, OutResultInfo, InIsCancelled, OutConnectionDropped)
```

<a id="sym-152467"></a>

## FPerforceConnection::RunCommand

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 140 · prototype

```
bool FPerforceConnection::RunCommand(const FString & InCommand,const TArray<FString> & InParameters,FP4RecordSet & OutRecordSet,TArray<FSharedBuffer> * OutData,FSourceControlResultInfo & OutResultInfo,FOnIsCancelled InIsCancelled,bool & OutConnectionDropped,ERunCommandFlags RunFlags=ERunCommandFlags::Default)
```

[Разбор связанной реализации](symbols-0153.md#sym-152441)

Комментарий исходника

```
Runs internal perforce command, catches exceptions, returns results
```

<a id="sym-152468"></a>

## FPerforceConnection::CreatePendingChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 145 · prototype

```
int32 FPerforceConnection::CreatePendingChangelist(const FText & Description,const TArray<FString> & InFiles,FOnIsCancelled InIsCancelled,FSourceControlResultInfo & OutResultInfo)
```

[Разбор связанной реализации](symbols-0153.md#sym-152442)

Комментарий исходника

```
Creates a changelist with the specified description
```

<a id="sym-152469"></a>

## FPerforceConnection::EditPendingChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 150 · prototype

```
int32 FPerforceConnection::EditPendingChangelist(const FText & NewDescription,int32 ChangelistNumber,FOnIsCancelled InIsCancelled,FSourceControlResultInfo & OutResultInfo)
```

[Разбор связанной реализации](symbols-0153.md#sym-152443)

Комментарий исходника

```
Edits a changelist with a new description
```

<a id="sym-152470"></a>

## FPerforceConnection::CreateWorkspace

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 161 · prototype

```
bool FPerforceConnection::CreateWorkspace(FStringView WorkspaceSpec,FOnIsCancelled InIsCancelled,FSourceControlResultInfo & OutResultInfo)
```

[Разбор связанной реализации](symbols-0153.md#sym-152444)

Комментарий исходника

```
Creates a workspace based on the spec provided via the WorkspaceSpec.

@param WorkspaceSpec		The specification of the workspace to create
@param InIsCancelled		Delegate allowing the canceling of the command if needed
@param OutResultInfo		Struct that will end up containing info and error messages for the operation

@return Returns true if no errors were encountered, otherwise false
```

<a id="sym-152471"></a>

## FPerforceConnection::Login

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 168 · prototype

```
bool FPerforceConnection::Login(const FPerforceConnectionInfo & InConnectionInfo)
```

[Разбор связанной реализации](symbols-0153.md#sym-152432)

Комментарий исходника

```
Attempt to login - some servers will require this 
@param	InConnectionInfo		Credentials to use
@return true if successful
```

<a id="sym-152472"></a>

## FPerforceConnection::EstablishConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 176 · prototype

```
void FPerforceConnection::EstablishConnection(const FPerforceConnectionInfo & InConnectionInfo,FSourceControlResultInfo * OutResultInfo)
```

[Разбор связанной реализации](symbols-0153.md#sym-152445)

Комментарий исходника

```
Make a valid connection if possible
@param InConnectionInfo		Connection credentials
@param OutResultInfo Optional structure to store errors encountered while establishing the connection.
                     When set to nullptr, errors will be immediately logged.
```

<a id="sym-152473"></a>

## FPerforceConnection::GetUser

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 183 · prototype

```
FString FPerforceConnection::GetUser()
```

[Разбор связанной реализации](symbols-0153.md#sym-152446)

Комментарий исходника

```
Return the user of the connection

@return The current perforce user, this will be blank if the connect failed.
```

<a id="sym-152474"></a>

## FScopedPerforceConnection::FScopedPerforceConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 219 · prototype

```
FScopedPerforceConnection::FScopedPerforceConnection(class FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152447)

Комментарий исходника

```
Constructor - establish a connection.
The concurrency of the passed in command determines whether the persistent connection is 
used or another connection is established (connections cannot safely be used across different
threads).
```

<a id="sym-152475"></a>

## FScopedPerforceConnection::FScopedPerforceConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 226 · prototype

```
FScopedPerforceConnection::FScopedPerforceConnection(EConcurrency::Type InConcurrency,FPerforceSourceControlProvider & SCCProvider)
```

[Разбор связанной реализации](symbols-0153.md#sym-152448)

Комментарий исходника

```
Constructor - establish a connection.
The concurrency passed in determines whether the persistent connection is used or another 
connection is established (connections cannot safely be used across different threads).
```

<a id="sym-152476"></a>

## FScopedPerforceConnection::~FScopedPerforceConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 231 · prototype

```
FScopedPerforceConnection::~FScopedPerforceConnection()
```

[Разбор связанной реализации](symbols-0153.md#sym-152450)

Комментарий исходника

```
Destructor - disconnect if this is a temporary connection
```

<a id="sym-152477"></a>

## FScopedPerforceConnection::GetConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 234 · function

```
FPerforceConnection & FScopedPerforceConnection::GetConnection() const
```

Границы Ctags · строки 234–237

```
236 Возвращает *Connection
```

<a id="sym-152478"></a>

## FScopedPerforceConnection::IsValid

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 240 · function

```
bool FScopedPerforceConnection::IsValid() const
```

Результат определяет оператор != для левого операнда Connection и правого операнда NULL.

AST · строки 240–243

```
242 Возвращает Connection != NULL
```

<a id="sym-152479"></a>

## FScopedPerforceConnection::Initialize

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceConnection.h, строка 247 · prototype

```
void FScopedPerforceConnection::Initialize(const FPerforceConnectionInfo & InConnectionInfo,FPerforceSourceControlProvider & SCCProvider,FSourceControlResultInfo * OutResultInfo)
```

[Разбор связанной реализации](symbols-0153.md#sym-152449)

Комментарий исходника

```
Set up the connection
```

<a id="sym-152480"></a>

## FTSMessageLog::FTSMessageLog

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceMessageLog.h, строка 22 · prototype

```
FTSMessageLog::FTSMessageLog()
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-152481"></a>

## FTSMessageLog::FTSMessageLog

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceMessageLog.h, строка 23 · function

```
FTSMessageLog::FTSMessageLog(const FName & InLogName)
```

AST · строки 23–25

```
24 Инициализирует — : Log(InLogName)
25 Пустое тело функции.
```

<a id="sym-152482"></a>

## FTSMessageLog::FTSMessageLog

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceMessageLog.h, строка 27 · prototype

```
FTSMessageLog::FTSMessageLog(FTSMessageLog &&)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152483"></a>

## FTSMessageLog::operator =

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceMessageLog.h, строка 28 · prototype

```
FTSMessageLog & FTSMessageLog::operator =(FTSMessageLog &&)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152484"></a>

## FTSMessageLog::FTSMessageLog

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceMessageLog.h, строка 30 · prototype

```
FTSMessageLog::FTSMessageLog(const FTSMessageLog &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-152485"></a>

## FTSMessageLog::operator =

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceMessageLog.h, строка 31 · prototype

```
FTSMessageLog & FTSMessageLog::operator =(const FTSMessageLog &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-152486"></a>

## FTSMessageLog::~FTSMessageLog

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceMessageLog.h, строка 33 · prototype

```
FTSMessageLog::~FTSMessageLog()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152487"></a>

## FTSMessageLog::Message

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceMessageLog.h, строка 35 · function

```
TSharedRef<FTokenizedMessage> FTSMessageLog::Message(EMessageSeverity::Type InSeverity,const FText & InMessage=FText ())
```

AST · строки 35–48

```
37 Если (IsInGameThread())
39   Возвращает Log.Message(InSeverity, InMessage)
41 Иначе
43   Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(InSeverity, InMessage);
44   Вызывает UE_LOGF(LogSourceControl, Display, "%ls", *Message->ToText().ToString())
46   Возвращает Message
```

<a id="sym-152488"></a>

## FTSMessageLog::Error

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceMessageLog.h, строка 50 · function

```
TSharedRef<FTokenizedMessage> FTSMessageLog::Error(const FText & InMessage=FText ())
```

AST · строки 50–63

```
52 Если (IsInGameThread())
54   Возвращает Log.Error(InMessage)
56 Иначе
58   Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error, InMessage);
59   Вызывает UE_LOGF(LogSourceControl, Error, "%ls", *Message->ToText().ToString())
61   Возвращает Message
```

<a id="sym-152489"></a>

## FTSMessageLog::PerformanceWarning

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceMessageLog.h, строка 65 · function

```
TSharedRef<FTokenizedMessage> FTSMessageLog::PerformanceWarning(const FText & InMessage=FText ())
```

AST · строки 65–78

```
67 Если (IsInGameThread())
69   Возвращает Log.PerformanceWarning(InMessage)
71 Иначе
73   Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::PerformanceWarning, InMessage);
74   Вызывает UE_LOGF(LogSourceControl, Warning, "%ls", *Message->ToText().ToString())
76   Возвращает Message
```

<a id="sym-152490"></a>

## FTSMessageLog::Warning

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceMessageLog.h, строка 80 · function

```
TSharedRef<FTokenizedMessage> FTSMessageLog::Warning(const FText & InMessage=FText ())
```

AST · строки 80–93

```
82 Если (IsInGameThread())
84   Возвращает Log.Warning(InMessage)
86 Иначе
88   Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Warning, InMessage);
89   Вызывает UE_LOGF(LogSourceControl, Warning, "%ls", *Message->ToText().ToString())
91   Возвращает Message
```

<a id="sym-152491"></a>

## FTSMessageLog::Info

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceMessageLog.h, строка 95 · function

```
TSharedRef<FTokenizedMessage> FTSMessageLog::Info(const FText & InMessage=FText ())
```

AST · строки 95–108

```
97 Если (IsInGameThread())
99   Возвращает Log.Info(InMessage)
101 Иначе
103   Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Info, InMessage);
104   Вызывает UE_LOGF(LogSourceControl, Display, "%ls", *Message->ToText().ToString())
106   Возвращает Message
```

<a id="sym-152492"></a>

## FPerforceSourceControlChangelist::DefaultChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelist.cpp, строка 6 · prototype

```
const FPerforceSourceControlChangelist FPerforceSourceControlChangelist::DefaultChangelist(DEFAULT_CHANGELIST_NUMBER)
```

Реализация для этой записи пока не установлена.

<a id="sym-152493"></a>

## FPerforceSourceControlChangelist::FPerforceSourceControlChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelist.cpp, строка 8 · function

```
FPerforceSourceControlChangelist::FPerforceSourceControlChangelist()
```

AST · строки 8–12

```
9 Инициализирует — : ChangelistNumber(DEFAULT_CHANGELIST_NUMBER) , bInitialized(false)
11 Пустое тело функции.
```

<a id="sym-152494"></a>

## FPerforceSourceControlChangelist::FPerforceSourceControlChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelist.h, строка 11 · prototype

```
FPerforceSourceControlChangelist::FPerforceSourceControlChangelist()
```

[Разбор связанной реализации](symbols-0153.md#sym-152493)

<a id="sym-152495"></a>

## FPerforceSourceControlChangelist::FPerforceSourceControlChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelist.h, строка 13 · function

```
FPerforceSourceControlChangelist::FPerforceSourceControlChangelist(int32 InChangelistNumber)
```

AST · строки 13–17

```
14 Инициализирует — : ChangelistNumber(InChangelistNumber) , bInitialized(true)
16 Пустое тело функции.
```

<a id="sym-152496"></a>

## FPerforceSourceControlChangelist::CanDelete

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelist.h, строка 19 · function

```
bool FPerforceSourceControlChangelist::CanDelete() const
```

AST · строки 19–22

```
21 Возвращает !IsDefault()
```

<a id="sym-152497"></a>

## FPerforceSourceControlChangelist::operator ==

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelist.h, строка 24 · function

```
bool FPerforceSourceControlChangelist::operator ==(const FPerforceSourceControlChangelist & InOther) const
```

Результат определяет оператор == для левого операнда ChangelistNumber и правого операнда InOther.ChangelistNumber.

AST · строки 24–27

```
26 Возвращает ChangelistNumber == InOther.ChangelistNumber
```

<a id="sym-152498"></a>

## FPerforceSourceControlChangelist::operator !=

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelist.h, строка 29 · function

```
bool FPerforceSourceControlChangelist::operator !=(const FPerforceSourceControlChangelist & InOther) const
```

Результат определяет оператор != для левого операнда ChangelistNumber и правого операнда InOther.ChangelistNumber.

AST · строки 29–32

```
31 Возвращает ChangelistNumber != InOther.ChangelistNumber
```

<a id="sym-152499"></a>

## FPerforceSourceControlChangelist::IsDefault

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelist.h, строка 34 · function

```
bool FPerforceSourceControlChangelist::IsDefault() const
```

Результат определяет оператор == для левого операнда ChangelistNumber и правого операнда DefaultChangelist.ChangelistNumber.

AST · строки 34–37

```
36 Возвращает ChangelistNumber == DefaultChangelist.ChangelistNumber
```

<a id="sym-152500"></a>

## FPerforceSourceControlChangelist::IsInitialized

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelist.h, строка 39 · function

```
bool FPerforceSourceControlChangelist::IsInitialized() const
```

AST · строки 39–42

```
41 Возвращает bInitialized
```

<a id="sym-152501"></a>

## FPerforceSourceControlChangelist::Reset

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelist.h, строка 44 · function

```
void FPerforceSourceControlChangelist::Reset()
```

AST · строки 44–48

```
46 Записывает в ChangelistNumber значение DefaultChangelist.ChangelistNumber
47 Записывает в bInitialized значение false
```

<a id="sym-152502"></a>

## GetTypeHash

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelist.h, строка 50 · function

```
uint32 GetTypeHash(const FPerforceSourceControlChangelist & PerforceChangelist)
```

Возвращает результат GetTypeHash с аргументами PerforceChangelist.ChangelistNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает GetTypeHash(PerforceChangelist.ChangelistNumber)
```

<a id="sym-152503"></a>

## FPerforceSourceControlChangelist::ToString

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelist.h, строка 55 · function

```
FString FPerforceSourceControlChangelist::ToString() const
```

AST · строки 55–58

```
57 Возвращает ChangelistNumber != DefaultChangelist.ChangelistNumber ? FString::FromInt(ChangelistNumber) : TEXT("default")
```

<a id="sym-152504"></a>

## FPerforceSourceControlChangelist::ToInt

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelist.h, строка 60 · function

```
int32 FPerforceSourceControlChangelist::ToInt() const
```

AST · строки 60–63

```
62 Возвращает ChangelistNumber
```

<a id="sym-152505"></a>

## FPerforceSourceControlChangelist::GetIdentifier

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelist.h, строка 65 · function

```
FString FPerforceSourceControlChangelist::GetIdentifier() const
```

Возвращает результат ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает ToString()
```

<a id="sym-152506"></a>

## FPerforceSourceControlChangelistState::FPerforceSourceControlChangelistState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.cpp, строка 7 · function

```
FPerforceSourceControlChangelistState::FPerforceSourceControlChangelistState(const FPerforceSourceControlChangelist & InChangelist)
```

AST · строки 7–11

```
8 Инициализирует — : Changelist(InChangelist) , bHasShelvedFiles(false)
10 Пустое тело функции.
```

<a id="sym-152507"></a>

## FPerforceSourceControlChangelistState::GetIconName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.cpp, строка 13 · function

```
FName FPerforceSourceControlChangelistState::GetIconName() const
```

AST · строки 13–17

```
16 Возвращает Files.Num() > 0 ? FName("SourceControl.Changelist") : FName("SourceControl.ShelvedCHangelist")
```

<a id="sym-152508"></a>

## FPerforceSourceControlChangelistState::GetSmallIconName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.cpp, строка 19 · function

```
FName FPerforceSourceControlChangelistState::GetSmallIconName() const
```

Возвращает результат GetIconName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает GetIconName()
```

<a id="sym-152509"></a>

## FPerforceSourceControlChangelistState::GetDisplayText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.cpp, строка 24 · function

```
FText FPerforceSourceControlChangelistState::GetDisplayText() const
```

AST · строки 24–27

```
26 Возвращает FText::FromString(Changelist.ToString())
```

<a id="sym-152510"></a>

## FPerforceSourceControlChangelistState::GetDescriptionText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.cpp, строка 29 · function

```
FText FPerforceSourceControlChangelistState::GetDescriptionText() const
```

Возвращает результат FText::FromString с аргументами Description. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FText::FromString(Description)
```

<a id="sym-152511"></a>

## FPerforceSourceControlChangelistState::GetDisplayTooltip

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.cpp, строка 34 · function

```
FText FPerforceSourceControlChangelistState::GetDisplayTooltip() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "Tooltip". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LOCTEXT("Tooltip", "Tooltip")
```

<a id="sym-152512"></a>

## FPerforceSourceControlChangelistState::GetTimeStamp

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.cpp, строка 39 · function

```
const FDateTime & FPerforceSourceControlChangelistState::GetTimeStamp() const
```

Границы Ctags · строки 39–42

```
41 Возвращает TimeStamp
```

<a id="sym-152513"></a>

## FPerforceSourceControlChangelistState::GetFilesStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.cpp, строка 44 · function

```
const TArray<FSourceControlStateRef> FPerforceSourceControlChangelistState::GetFilesStates() const
```

AST · строки 44–47

```
46 Возвращает Files
```

<a id="sym-152514"></a>

## FPerforceSourceControlChangelistState::GetFilesStatesNum

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.cpp, строка 49 · function

```
int32 FPerforceSourceControlChangelistState::GetFilesStatesNum() const
```

Возвращает результат Files.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает Files.Num()
```

<a id="sym-152515"></a>

## FPerforceSourceControlChangelistState::GetShelvedFilesStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.cpp, строка 54 · function

```
const TArray<FSourceControlStateRef> FPerforceSourceControlChangelistState::GetShelvedFilesStates() const
```

AST · строки 54–59

```
56 Объявляет — TArray<FSourceControlStateRef> Result;
57 Вызывает ShelvedFiles.GenerateValueArray(Result)
58 Возвращает Result
```

<a id="sym-152516"></a>

## FPerforceSourceControlChangelistState::GetShelvedFilesStatesNum

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.cpp, строка 61 · function

```
int32 FPerforceSourceControlChangelistState::GetShelvedFilesStatesNum() const
```

Возвращает результат ShelvedFiles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает ShelvedFiles.Num()
```

<a id="sym-152517"></a>

## FPerforceSourceControlChangelistState::GetChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.cpp, строка 66 · function

```
FSourceControlChangelistRef FPerforceSourceControlChangelistState::GetChangelist() const
```

AST · строки 66–70

```
68 Объявляет — FPerforceSourceControlChangelistRef ChangelistCopy = MakeShareable( new FPerforceSourceControlChangelist(Changelist));
69 Возвращает StaticCastSharedRef<ISourceControlChangelist>(ChangelistCopy)
```

<a id="sym-152518"></a>

## FPerforceSourceControlChangelistState::FPerforceSourceControlChangelistState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.h, строка 13 · prototype

```
FPerforceSourceControlChangelistState::FPerforceSourceControlChangelistState(const FPerforceSourceControlChangelist & InChangelist)
```

[Разбор связанной реализации](symbols-0153.md#sym-152506)

<a id="sym-152519"></a>

## FPerforceSourceControlChangelistState::GetIconName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.h, строка 19 · prototype

```
FName FPerforceSourceControlChangelistState::GetIconName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152507)

Комментарий исходника

```
Get the name of the icon graphic we should use to display the state in a UI.
@returns the name of the icon to display
```

<a id="sym-152520"></a>

## FPerforceSourceControlChangelistState::GetSmallIconName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.h, строка 25 · prototype

```
FName FPerforceSourceControlChangelistState::GetSmallIconName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152508)

Комментарий исходника

```
Get the name of the small icon graphic we should use to display the state in a UI.
@returns the name of the icon to display
```

<a id="sym-152521"></a>

## FPerforceSourceControlChangelistState::GetDisplayText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.h, строка 31 · prototype

```
FText FPerforceSourceControlChangelistState::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152509)

Комментарий исходника

```
Get a text representation of the state
@returns	the text to display for this state
```

<a id="sym-152522"></a>

## FPerforceSourceControlChangelistState::GetDescriptionText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.h, строка 37 · prototype

```
FText FPerforceSourceControlChangelistState::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152510)

Комментарий исходника

```
Get a text representation of the state
@returns	the text to display for this state
```

<a id="sym-152523"></a>

## FPerforceSourceControlChangelistState::SupportsPersistentDescription

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.h, строка 44 · function

```
bool FPerforceSourceControlChangelistState::SupportsPersistentDescription() const
```

AST · строки 44–44

```
44 Возвращает !Changelist.IsDefault()
```

<a id="sym-152524"></a>

## FPerforceSourceControlChangelistState::GetDisplayTooltip

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.h, строка 50 · prototype

```
FText FPerforceSourceControlChangelistState::GetDisplayTooltip() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152511)

Комментарий исходника

```
Get a tooltip to describe this state
@returns	the text to display for this states tooltip
```

<a id="sym-152525"></a>

## FPerforceSourceControlChangelistState::GetTimeStamp

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.h, строка 56 · prototype

```
const FDateTime & FPerforceSourceControlChangelistState::GetTimeStamp() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152512)

Комментарий исходника

```
Get the timestamp of the last update that was made to this state.
@returns	the timestamp of the last update
```

<a id="sym-152526"></a>

## FPerforceSourceControlChangelistState::GetFilesStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.h, строка 58 · prototype

```
const TArray<FSourceControlStateRef> FPerforceSourceControlChangelistState::GetFilesStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152513)

<a id="sym-152527"></a>

## FPerforceSourceControlChangelistState::GetFilesStatesNum

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.h, строка 59 · prototype

```
int32 FPerforceSourceControlChangelistState::GetFilesStatesNum() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152514)

<a id="sym-152528"></a>

## FPerforceSourceControlChangelistState::GetShelvedFilesStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.h, строка 61 · prototype

```
const TArray<FSourceControlStateRef> FPerforceSourceControlChangelistState::GetShelvedFilesStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152515)

<a id="sym-152529"></a>

## FPerforceSourceControlChangelistState::GetShelvedFilesStatesNum

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.h, строка 62 · prototype

```
int32 FPerforceSourceControlChangelistState::GetShelvedFilesStatesNum() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152516)

<a id="sym-152530"></a>

## FPerforceSourceControlChangelistState::GetChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlChangelistState.h, строка 64 · prototype

```
FSourceControlChangelistRef FPerforceSourceControlChangelistState::GetChangelist() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152517)

<a id="sym-152531"></a>

## FPerforceSourceControlCommand::FPerforceSourceControlCommand

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.cpp, строка 10 · function

```
FPerforceSourceControlCommand::FPerforceSourceControlCommand(const TSharedRef<class ISourceControlOperation,ESPMode::ThreadSafe> & InOperation,const TSharedRef<class IPerforceSourceControlWorker,ESPMode::ThreadSafe> & InWorker,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 10–26

```
11 Инициализирует — : Operation(InOperation) , Worker(InWorker) , OperationCompleteDelegate(InOperationCompleteDelegate) , bExecuteProcessed(0) , bCancelled(0) , bConnectionWasSuccessful(0) , bCancelledWhileTryingToConnect(0) , bCommandSuccessful(false) , bConnectionDropped(false) , bAutoDelete(true) , Concurrency(EConcurrency::Synchronous)
24 Вызывает check(IsInGameThread() || InOperation->CanBeCalledFromBackgroundThreads())
25 Записывает в ConnectionInfo значение Worker->GetSCCProvider().AccessSettings().GetConnectionInfo()
```

<a id="sym-152532"></a>

## FPerforceSourceControlCommand::DoWork

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.cpp, строка 28 · function

```
bool FPerforceSourceControlCommand::DoWork()
```

AST · строки 28–34

```
30 Записывает в bCommandSuccessful значение Worker->Execute(*this)
31 Вызывает FPlatformAtomics::InterlockedExchange(&bExecuteProcessed, 1)
33 Возвращает bCommandSuccessful
```

<a id="sym-152533"></a>

## FPerforceSourceControlCommand::Abandon

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.cpp, строка 36 · function

```
void FPerforceSourceControlCommand::Abandon()
```

Передаёт управление FPlatformAtomics::InterlockedExchange с аргументами &bExecuteProcessed, 1. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FPlatformAtomics::InterlockedExchange(&bExecuteProcessed, 1)
```

<a id="sym-152534"></a>

## FPerforceSourceControlCommand::DoThreadedWork

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.cpp, строка 41 · function

```
void FPerforceSourceControlCommand::DoThreadedWork()
```

AST · строки 41–45

```
43 Записывает в Concurrency значение EConcurrency::Asynchronous
44 Вызывает DoWork()
```

<a id="sym-152535"></a>

## FPerforceSourceControlCommand::Cancel

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.cpp, строка 47 · function

```
void FPerforceSourceControlCommand::Cancel()
```

Передаёт управление FPlatformAtomics::InterlockedExchange с аргументами &bCancelled, 1. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает FPlatformAtomics::InterlockedExchange(&bCancelled, 1)
```

<a id="sym-152536"></a>

## FPerforceSourceControlCommand::MarkConnectionAsSuccessful

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.cpp, строка 52 · function

```
void FPerforceSourceControlCommand::MarkConnectionAsSuccessful()
```

Передаёт управление FPlatformAtomics::InterlockedExchange с аргументами &bConnectionWasSuccessful, 1. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает FPlatformAtomics::InterlockedExchange(&bConnectionWasSuccessful, 1)
```

<a id="sym-152537"></a>

## FPerforceSourceControlCommand::CancelWhileTryingToConnect

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.cpp, строка 57 · function

```
void FPerforceSourceControlCommand::CancelWhileTryingToConnect()
```

Передаёт управление FPlatformAtomics::InterlockedExchange с аргументами &bCancelledWhileTryingToConnect, 1. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает FPlatformAtomics::InterlockedExchange(&bCancelledWhileTryingToConnect, 1)
```

<a id="sym-152538"></a>

## FPerforceSourceControlCommand::IsCanceled

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.cpp, строка 62 · function

```
bool FPerforceSourceControlCommand::IsCanceled() const
```

Результат определяет оператор != для левого операнда bCancelled и правого операнда 0.

AST · строки 62–65

```
64 Возвращает bCancelled != 0
```

<a id="sym-152539"></a>

## FPerforceSourceControlCommand::WasConnectionSuccessful

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.cpp, строка 67 · function

```
bool FPerforceSourceControlCommand::WasConnectionSuccessful() const
```

Результат определяет оператор != для левого операнда bConnectionWasSuccessful и правого операнда 0.

AST · строки 67–70

```
69 Возвращает bConnectionWasSuccessful != 0
```

<a id="sym-152540"></a>

## FPerforceSourceControlCommand::WasCanceledWhileTryingToConnect

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.cpp, строка 72 · function

```
bool FPerforceSourceControlCommand::WasCanceledWhileTryingToConnect() const
```

Результат определяет оператор != для левого операнда bCancelledWhileTryingToConnect и правого операнда 0.

AST · строки 72–75

```
74 Возвращает bCancelledWhileTryingToConnect != 0
```

<a id="sym-152541"></a>

## FPerforceSourceControlCommand::ReturnResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.cpp, строка 77 · function

```
ECommandResult::Type FPerforceSourceControlCommand::ReturnResults()
```

AST · строки 77–87

```
80 Вызывает Operation->AppendResultInfo(ResultInfo)
83 Объявляет — ECommandResult::Type Result = bCancelled ? ECommandResult::Cancelled : (bCommandSuccessful ? ECommandResult::Succeeded : ECommandResult::Failed);
84 Вызывает OperationCompleteDelegate.ExecuteIfBound(Operation, Result)
86 Возвращает Result
```

<a id="sym-152542"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.h, строка 11 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnIsCancelled)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsCancelled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-152543"></a>

## FPerforceSourceControlCommand::FPerforceSourceControlCommand

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.h, строка 20 · prototype

```
FPerforceSourceControlCommand::FPerforceSourceControlCommand(const TSharedRef<class ISourceControlOperation,ESPMode::ThreadSafe> & InOperation,const TSharedRef<class IPerforceSourceControlWorker,ESPMode::ThreadSafe> & InWorker,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0153.md#sym-152531)

<a id="sym-152544"></a>

## FPerforceSourceControlCommand::DoWork

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.h, строка 26 · prototype

```
bool FPerforceSourceControlCommand::DoWork()
```

[Разбор связанной реализации](symbols-0153.md#sym-152532)

Комментарий исходника

```
This is where the real thread work is done. All work that is done for
this queued object should be done from within the call to this function.
```

<a id="sym-152545"></a>

## FPerforceSourceControlCommand::Abandon

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.h, строка 34 · prototype

```
void FPerforceSourceControlCommand::Abandon()
```

[Разбор связанной реализации](symbols-0153.md#sym-152533)

Комментарий исходника

```
Tells the queued work that it is being abandoned so that it can do
per object clean up as needed. This will only be called if it is being
abandoned before completion. NOTE: This requires the object to delete
itself using whatever heap it was allocated in.
```

<a id="sym-152546"></a>

## FPerforceSourceControlCommand::DoThreadedWork

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.h, строка 40 · prototype

```
void FPerforceSourceControlCommand::DoThreadedWork()
```

[Разбор связанной реализации](symbols-0153.md#sym-152534)

Комментарий исходника

```
This method is also used to tell the object to cleanup but not before
the object has finished it's work.
```

<a id="sym-152547"></a>

## FPerforceSourceControlCommand::Cancel

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.h, строка 43 · prototype

```
void FPerforceSourceControlCommand::Cancel()
```

[Разбор связанной реализации](symbols-0153.md#sym-152535)

Комментарий исходника

```
Attempt to cancel the operation
```

<a id="sym-152548"></a>

## FPerforceSourceControlCommand::MarkConnectionAsSuccessful

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.h, строка 46 · prototype

```
void FPerforceSourceControlCommand::MarkConnectionAsSuccessful()
```

[Разбор связанной реализации](symbols-0153.md#sym-152536)

Комментарий исходника

```
Mark the connection to the server as successful
```

<a id="sym-152549"></a>

## FPerforceSourceControlCommand::CancelWhileTryingToConnect

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.h, строка 49 · prototype

```
void FPerforceSourceControlCommand::CancelWhileTryingToConnect()
```

[Разбор связанной реализации](symbols-0153.md#sym-152537)

Комментарий исходника

```
Mark as canceled while trying to connect
```

<a id="sym-152550"></a>

## FPerforceSourceControlCommand::IsCanceled

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.h, строка 52 · prototype

```
bool FPerforceSourceControlCommand::IsCanceled() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152538)

Комментарий исходника

```
Is the operation canceled?
```

<a id="sym-152551"></a>

## FPerforceSourceControlCommand::WasConnectionSuccessful

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.h, строка 55 · prototype

```
bool FPerforceSourceControlCommand::WasConnectionSuccessful() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152539)

Комментарий исходника

```
Was the connection to the server successful?
```

<a id="sym-152552"></a>

## FPerforceSourceControlCommand::WasCanceledWhileTryingToConnect

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.h, строка 58 · prototype

```
bool FPerforceSourceControlCommand::WasCanceledWhileTryingToConnect() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152540)

Комментарий исходника

```
Was the operation canceled while trying to connect?
```

<a id="sym-152553"></a>

## FPerforceSourceControlCommand::ReturnResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlCommand.h, строка 61 · prototype

```
ECommandResult::Type FPerforceSourceControlCommand::ReturnResults()
```

[Разбор связанной реализации](symbols-0153.md#sym-152541)

Комментарий исходника

```
Save any results and call any registered callbacks.
```

<a id="sym-152554"></a>

## FGetProjectWorkspaces::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlInternalOperations.h, строка 22 · function

```
FName FGetProjectWorkspaces::GetName() const
```

AST · строки 22–25

```
24 Возвращает "GetProjectWorkspaces"
```

<a id="sym-152555"></a>

## FPerforceSourceControlLabel::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlLabel.cpp, строка 14 · function

```
const FString & FPerforceSourceControlLabel::GetName() const
```

Границы Ctags · строки 14–17

```
16 Возвращает Name
```

<a id="sym-152556"></a>

## ParseFilesResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlLabel.cpp, строка 19 · function

```
void ParseFilesResults(FPerforceSourceControlProvider & SCCProvider,const FP4RecordSet & InRecords,TArray<TSharedRef<ISourceControlRevision,ESPMode::ThreadSafe>> & OutRevisions)
```

AST · строки 19–42

```
22 Перебор — for (const FP4Record& ClientRecord : InRecords)
24   Объявляет — const FString& DepotFile = ClientRecord(TEXT("depotFile"));
25   Объявляет — const FString& RevisionNumber = ClientRecord(TEXT("rev"));
26   Объявляет — const FString& Date = ClientRecord(TEXT("time"));
27   Объявляет — const FString& ChangelistNumber = ClientRecord(TEXT("change"));
28   Объявляет — const FString& Action = ClientRecord(TEXT("action"));
29   Вызывает check(RevisionNumber.Len() != 0)
33   Объявляет — TSharedRef<FPerforceSourceControlRevision, ESPMode::ThreadSafe> Revision = MakeShared<FPerforceSourceControlRevision>(SCCProvider);
34   Записывает в Revision->FileName значение DepotFile
35   Записывает в Revision->RevisionNumber значение FCString::Atoi(*RevisionNumber)
36   Записывает в Revision->ChangelistNumber значение FCString::Atoi(*ChangelistNumber)
37   Записывает в Revision->Action значение Action
38   Записывает в Revision->Date значение FDateTime(1970, 1, 1, 0, 0, 0, 0) + FTimespan::FromSeconds(FCString::Atoi(*Date))
40   Вызывает OutRevisions.Add(Revision)
```

<a id="sym-152557"></a>

## FPerforceSourceControlLabel::FPerforceSourceControlLabel

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlLabel.cpp, строка 44 · function

```
FPerforceSourceControlLabel::FPerforceSourceControlLabel(FPerforceSourceControlProvider & InSCCProvider,const FString & InName)
```

AST · строки 44–48

```
45 Инициализирует — : SCCProvider(InSCCProvider) , Name(InName)
47 Пустое тело функции.
```

<a id="sym-152558"></a>

## FPerforceSourceControlLabel::GetFileRevisions

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlLabel.cpp, строка 50 · function

```
bool FPerforceSourceControlLabel::GetFileRevisions(const TArray<FString> & InFiles,TArray<TSharedRef<ISourceControlRevision,ESPMode::ThreadSafe>> & OutRevisions) const
```

AST · строки 50–81

```
52 Объявляет — bool bCommandOK = false;
54 Объявляет — FScopedPerforceConnection ScopedConnection(EConcurrency::Synchronous, GetSCCProvider());
55 Если (ScopedConnection.IsValid())
57   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
58   Объявляет — FP4RecordSet Records;
59   Объявляет — TArray<FString> Parameters;
60   Объявляет — FSourceControlResultInfo ResultInfo;
61   Цикл — for(auto Iter(InFiles.CreateConstIterator()); Iter; Iter++)
63     Вызывает Parameters.Add(*Iter + TEXT("@") + Name)
65   Объявляет — bool bConnectionDropped = false;
66   Записывает в bCommandOK значение Connection.RunCommand(TEXT("files"), Parameters, Records, ResultInfo, FOnIsCancelled(), bConnectionDropped)
67   Если (bCommandOK)
69     Вызывает ParseFilesResults(GetSCCProvider(), Records, OutRevisions)
71   Иначе
73     Перебор — for (const FText& ErrorMsg : ResultInfo.ErrorMessages)
75       Вызывает FMessageLog("SourceControl").Error(FText::Format(LOCTEXT("GetFileRevisionsErrorFormat","GetFileRevisions Error: {0}"), ErrorMsg))
80 Возвращает bCommandOK
```

<a id="sym-152559"></a>

## FPerforceSourceControlLabel::Sync

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlLabel.cpp, строка 83 · function

```
bool FPerforceSourceControlLabel::Sync(const TArray<FString> & InFilenames) const
```

AST · строки 83–110

```
85 Объявляет — bool bCommandOK = false;
87 Объявляет — FScopedPerforceConnection ScopedConnection(EConcurrency::Synchronous, GetSCCProvider());
88 Если (ScopedConnection.IsValid())
90   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
91   Объявляет — FP4RecordSet Records;
92   Объявляет — FSourceControlResultInfo ResultInfo;
93   Объявляет — TArray<FString> Parameters;
94   Перебор — for(const auto& Filename : InFilenames)
96     Вызывает Parameters.Add(Filename + TEXT("@") + Name)
98   Объявляет — bool bConnectionDropped = false;
99   Записывает в bCommandOK значение Connection.RunCommand(TEXT("sync"), Parameters, Records, ResultInfo, FOnIsCancelled(), bConnectionDropped)
100   Если (!bCommandOK)
102     Перебор — for (const FText& ErrorMsg : ResultInfo.ErrorMessages)
104       Вызывает FMessageLog("SourceControl").Error(FText::Format(LOCTEXT("GetFileRevisionsSyncErrorFormat", "Sync Error: {0}"), ErrorMsg))
109 Возвращает bCommandOK
```

<a id="sym-152560"></a>

## FPerforceSourceControlLabel::FPerforceSourceControlLabel

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlLabel.h, строка 18 · prototype

```
FPerforceSourceControlLabel::FPerforceSourceControlLabel(FPerforceSourceControlProvider & InSCCProvider,const FString & InName)
```

[Разбор связанной реализации](symbols-0153.md#sym-152557)

<a id="sym-152561"></a>

## FPerforceSourceControlLabel::~FPerforceSourceControlLabel

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlLabel.h, строка 19 · prototype

```
FPerforceSourceControlLabel::~FPerforceSourceControlLabel()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152562"></a>

## FPerforceSourceControlLabel::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlLabel.h, строка 22 · prototype

```
const FString & FPerforceSourceControlLabel::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152555)

Комментарий исходника

```
ISourceControlLabel implementation
```

<a id="sym-152563"></a>

## FPerforceSourceControlLabel::GetFileRevisions

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlLabel.h, строка 23 · prototype

```
bool FPerforceSourceControlLabel::GetFileRevisions(const TArray<FString> & InFiles,TArray<TSharedRef<ISourceControlRevision,ESPMode::ThreadSafe>> & OutRevisions) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152558)

<a id="sym-152564"></a>

## FPerforceSourceControlLabel::Sync

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlLabel.h, строка 24 · prototype

```
bool FPerforceSourceControlLabel::Sync(const TArray<FString> & InFilenames) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152559)

<a id="sym-152565"></a>

## FPerforceSourceControlLabel::GetSCCProvider

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlLabel.h, строка 29 · function

```
FPerforceSourceControlProvider & FPerforceSourceControlLabel::GetSCCProvider() const
```

Границы Ctags · строки 29–32

```
31 Возвращает SCCProvider
```

<a id="sym-152566"></a>

## FPerforceSourceControlModule::StartupModule

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlModule.cpp, строка 13 · function

```
void FPerforceSourceControlModule::StartupModule()
```

AST · строки 13–20

```
16 Вызывает IPerforceSourceControlWorker::RegisterWorkers()
19 Вызывает IModularFeatures::Get().RegisterModularFeature( "SourceControl", &PerforceSourceControlProvider )
```

<a id="sym-152567"></a>

## FPerforceSourceControlModule::ShutdownModule

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlModule.cpp, строка 22 · function

```
void FPerforceSourceControlModule::ShutdownModule()
```

AST · строки 22–29

```
25 Вызывает PerforceSourceControlProvider.Close()
28 Вызывает IModularFeatures::Get().UnregisterModularFeature( "SourceControl", &PerforceSourceControlProvider )
```

<a id="sym-152568"></a>

## IMPLEMENT_MODULE

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlModule.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FPerforceSourceControlModule,PerforceSourceControl)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-152569"></a>

## FPerforceSourceControlModule::StartupModule

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlModule.h, строка 14 · prototype

```
void FPerforceSourceControlModule::StartupModule()
```

[Разбор связанной реализации](symbols-0153.md#sym-152566)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-152570"></a>

## FPerforceSourceControlModule::ShutdownModule

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlModule.h, строка 15 · prototype

```
void FPerforceSourceControlModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0153.md#sym-152567)

<a id="sym-152571"></a>

## __anon472909000111::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 43 · prototype

```
__anon472909000111::DECLARE_DELEGATE_RetVal_OneParam(FPerforceSourceControlWorkerRef,FGetPerforceSourceControlWorker,FPerforceSourceControlProvider &)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (FPerforceSourceControlWorkerRef,FGetPerforceSourceControlWorker,FPerforceSourceControlProvider &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-152572"></a>

## PerforceWorkersTedsUtility::UpdateEditorDataStorage

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 67 · function

```
void PerforceWorkersTedsUtility::UpdateEditorDataStorage(const FPerforceSourceControlState & State)
```

AST · строки 67–120

```
69 Объявляет — using namespace UE::Editor::DataStorage;
70 Объявляет — using namespace UE::Editor::RevisionControl;
72 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
73 Если (!DataStorage)
75   Завершает вызов без значения
78 Объявляет — const RowHandle Row = FindOrAddPackageRow(*DataStorage, State.GetFilename());
79 Если (Row == InvalidRowHandle)
81   Завершает вызов без значения
84 Объявляет — FSccStateColumn StateColumn;
86 Если (State.IsSourceControlled())
91   Если (State.IsModified())
91     Записывает в StateColumn.Modification значение ESCCModification::Modified
92   Если (State.IsAdded())
92     Записывает в StateColumn.Modification значение ESCCModification::Added
93   Если (State.IsDeleted())
93     Записывает в StateColumn.Modification значение ESCCModification::Removed
94   Если (State.IsConflicted())
94     Записывает в StateColumn.Modification значение ESCCModification::Conflicted
96   Объявляет — const bool bIsCheckedOutByOther = State.IsCheckedOutOther(nullptr);
97   Если (bIsCheckedOutByOther && State.bExclusiveCheckout)
99     Записывает в StateColumn.bIsExternallyLocked значение true
102   Записывает в StateColumn.bIsLocked значение State.IsCheckedOut()
103   Записывает в StateColumn.bIsExternallyEdited значение bIsCheckedOutByOther
104   Записывает в StateColumn.bIsNotCurrent значение (State.LocalRevNumber < State.DepotRevNumber)
106 Иначе
108   Записывает в StateColumn.Modification значение ESCCModification::NotInDepot
111 Ветка препроцессора — #if SOURCE_CONTROL_WITH_SLATE
112   Объявляет — const FSlateIcon Icon = State.GetIcon();
113   Записывает в StateColumn.IconStyleSetName значение Icon.GetStyleSetName()
114   Записывает в StateColumn.IconStyleName значение Icon.GetStyleName()
115   Записывает в StateColumn.IconOverlayName значение Icon.GetOverlayStyleName()
116   Записывает в StateColumn.DisplayTooltip значение State.GetDisplayTooltip()
119 Вызывает ApplySccStateUpdate(*DataStorage, Row, StateColumn)
```

<a id="sym-152573"></a>

## InstantiateWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 124 · function

```
FPerforceSourceControlWorkerRef InstantiateWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 124–127

```
126 Возвращает MakeShared<Type>(InSourceControlProvider)
```

<a id="sym-152574"></a>

## IPerforceSourceControlWorker::RegisterWorkers

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 129 · function

```
void IPerforceSourceControlWorker::RegisterWorkers()
```

AST · строки 129–161

```
131 Вызывает WorkersMap.Add("Connect", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceConnectWorker>))
132 Вызывает WorkersMap.Add("CheckOut", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceCheckOutWorker>))
133 Вызывает WorkersMap.Add("UpdateStatus", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceUpdateStatusWorker>))
134 Вызывает WorkersMap.Add("MarkForAdd", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceMarkForAddWorker>))
135 Вызывает WorkersMap.Add("Delete", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceDeleteWorker>))
136 Вызывает WorkersMap.Add("Revert", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceRevertWorker>))
137 Вызывает WorkersMap.Add("Sync", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceSyncWorker>))
138 Вызывает WorkersMap.Add("CheckIn", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceCheckInWorker>))
139 Вызывает WorkersMap.Add("GetWorkspaces", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceGetWorkspacesWorker>))
140 Вызывает WorkersMap.Add("GetProjectWorkspaces", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceGetProjectWorkspacesWorker>))
141 Вызывает WorkersMap.Add("Copy", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceCopyWorker>))
142 Вызывает WorkersMap.Add("Resolve", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceResolveWorker>))
143 Вызывает WorkersMap.Add("ChangeStatus", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceChangeStatusWorker>))
144 Вызывает WorkersMap.Add("UpdateChangelistsStatus", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceGetPendingChangelistsWorker>))
145 Вызывает WorkersMap.Add("GetChangelistDetails", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceGetChangelistDetailsWorker>))
146 Вызывает WorkersMap.Add("NewChangelist", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceNewChangelistWorker>))
147 Вызывает WorkersMap.Add("DeleteChangelist", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceDeleteChangelistWorker>))
148 Вызывает WorkersMap.Add("EditChangelist", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceEditChangelistWorker>))
149 Вызывает WorkersMap.Add("RevertUnchanged", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceRevertUnchangedWorker>))
150 Вызывает WorkersMap.Add("MoveToChangelist", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceReopenWorker>))
151 Вызывает WorkersMap.Add("Shelve", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceShelveWorker>))
152 Вызывает WorkersMap.Add("Unshelve", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceUnshelveWorker>))
153 Вызывает WorkersMap.Add("DeleteShelved", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceDeleteShelveWorker>))
154 Вызывает WorkersMap.Add("DownloadFile", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceDownloadFileWorker>))
155 Вызывает WorkersMap.Add("CreateWorkspace", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceCreateWorkspaceWorker>))
156 Вызывает WorkersMap.Add("DeleteWorkspace", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceDeleteWorkspaceWorker>))
157 Вызывает WorkersMap.Add("GetFileList", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceGetFileListWorker>))
158 Вызывает WorkersMap.Add("GetFile", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceGetFileWorker>))
159 Вызывает WorkersMap.Add("GetSourceControlRevisionInfo", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceRevisionInfoWorker>))
160 Вызывает WorkersMap.Add("Where", FGetPerforceSourceControlWorker::CreateStatic(&InstantiateWorker<FPerforceWhereWorker>))
```

<a id="sym-152575"></a>

## IPerforceSourceControlWorker::CreateWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 163 · function

```
TSharedPtr<class IPerforceSourceControlWorker,ESPMode::ThreadSafe> IPerforceSourceControlWorker::CreateWorker(const FName & OperationName,FPerforceSourceControlProvider & SCCProvider)
```

AST · строки 163–172

```
165 Объявляет — const FGetPerforceSourceControlWorker* Operation = WorkersMap.Find(OperationName);
166 Если (Operation != nullptr)
168   Возвращает Operation->Execute(SCCProvider)
171 Возвращает nullptr
```

<a id="sym-152576"></a>

## FRemoveRedundantErrors::FRemoveRedundantErrors

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 179 · function

```
FRemoveRedundantErrors::FRemoveRedundantErrors(const FString & InFilter)
```

AST · строки 179–182

```
180 Инициализирует — : Filter(InFilter)
181 Пустое тело функции.
```

<a id="sym-152577"></a>

## FRemoveRedundantErrors::operator ()

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 184 · function

```
bool FRemoveRedundantErrors::operator ()(const FText & Text) const
```

AST · строки 184–192

```
186 Если (Text.ToString().Contains(Filter))
188   Возвращает true
191 Возвращает false
```

<a id="sym-152578"></a>

## FBranchModification::FBranchModification

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 200 · function

```
FBranchModification::FBranchModification(const FString & InBranchName,const FString & InFileName,const FString & InAction,int32 InChangeList,int64 InModTime)
```

AST · строки 200–207

```
201 Инициализирует — : BranchName(InBranchName) , FileName(InFileName) , Action(InAction) , ChangeList(InChangeList) , ModTime(InModTime)
206 Пустое тело функции.
```

<a id="sym-152579"></a>

## IsAddAction

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 220 · function

```
bool IsAddAction(const FString & Action)
```

AST · строки 220–223

```
222 Возвращает Action == TEXT("add") || Action == TEXT("move/add")
```

<a id="sym-152580"></a>

## IsDeleteAction

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 226 · function

```
bool IsDeleteAction(const FString & Action)
```

AST · строки 226–229

```
228 Возвращает Action == TEXT("delete") || Action == TEXT("move/delete") || Action == TEXT("deleted")
```

<a id="sym-152581"></a>

## RemoveRedundantErrors

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 235 · function

```
void RemoveRedundantErrors(FPerforceSourceControlCommand & InCommand,const FString & InFilter,bool bMoveToInfo=true)
```

AST · строки 235–259

```
237 Объявляет — bool bFoundRedundantError = false;
238 Цикл — for(auto Iter(InCommand.ResultInfo.ErrorMessages.CreateConstIterator()); Iter; Iter++)
242   Если (Iter->ToString().Contains(InFilter))
244     Если (bMoveToInfo)
246       Вызывает InCommand.ResultInfo.InfoMessages.Add(*Iter)
248     Записывает в bFoundRedundantError значение true
252 Вызывает InCommand.ResultInfo.ErrorMessages.RemoveAll( FRemoveRedundantErrors(InFilter) )
255 Если (bFoundRedundantError && InCommand.ResultInfo.ErrorMessages.Num() == 0 && !InCommand.bCommandSuccessful)
257   Записывает в InCommand.bCommandSuccessful значение true
```

<a id="sym-152582"></a>

## RemoveRedundantInfo

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 261 · function

```
void RemoveRedundantInfo(FPerforceSourceControlCommand & InCommand,const FString & InFilter,bool bMoveToError=true)
```

AST · строки 261–285

```
263 Объявляет — bool bFoundRedundantInfo = false;
265 Если (bMoveToError)
267   Перебор — for (const FText& Message : InCommand.ResultInfo.InfoMessages)
271     Если (Message.ToString().Contains(InFilter))
273       Вызывает InCommand.ResultInfo.ErrorMessages.Add(Message)
278 Записывает в bFoundRedundantInfo значение InCommand.ResultInfo.InfoMessages.RemoveAll(FRemoveRedundantErrors(InFilter)) > 0
281 Если (bFoundRedundantInfo && bMoveToError)
283   Записывает в InCommand.bCommandSuccessful значение false
```

<a id="sym-152583"></a>

## ReplaceErrors

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 297 · function

```
void ReplaceErrors(FPerforceSourceControlCommand & InCommand,const TCHAR * InMisleadingError,const TCHAR * InCorrectedError,bool bMoveToInfo)
```

AST · строки 297–328

```
299 Объявляет — TArray<FText>& ErrorMessages = InCommand.ResultInfo.ErrorMessages;
301 Цикл — for (int32 Index = 0; Index < ErrorMessages.Num(); ++Index)
303   Объявляет — const FString Error = ErrorMessages[Index].ToString();
305   Объявляет — const int32 Pos = Error.Find(InMisleadingError);
306   Если (Pos != INDEX_NONE)
308     Объявляет — TStringBuilder<128> NewError;
309     Операция — NewError << FStringView(Error).Left(Pos) << InCorrectedError << TEXT("\n")
311     Если (bMoveToInfo)
313       Вызывает InCommand.ResultInfo.InfoMessages.Add(FText::FromString(NewError.ToString()))
314       Вызывает ErrorMessages.RemoveAt(Index)
315       Операция — --Index
317     Иначе
319       Записывает в ErrorMessages[Index] значение FText::FromString(NewError.ToString())
324 Если (InCommand.ResultInfo.ErrorMessages.IsEmpty())
326   Записывает в InCommand.bCommandSuccessful значение true
```

<a id="sym-152584"></a>

## ParseRecordSet

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 331 · function

```
void ParseRecordSet(const FP4RecordSet & InRecords,TArray<FText> & OutResults)
```

AST · строки 331–343

```
333 Объявляет — const FString Delimiter = FString(TEXT(" "));
335 Цикл — for (int32 RecordIndex = 0; RecordIndex < InRecords.Num(); ++RecordIndex)
337   Объявляет — const FP4Record& ClientRecord = InRecords[RecordIndex];
338   Цикл — for(FP4Record::TConstIterator It = ClientRecord.CreateConstIterator(); It; ++It)
340     Вызывает OutResults.Add(FText::FromString(It.Key() + Delimiter + It.Value()))
```

<a id="sym-152585"></a>

## ParseRecordSetForState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 346 · function

```
void ParseRecordSetForState(const FP4RecordSet & InRecords,TMap<FString,EPerforceState::Type> & OutResults,bool bConsiderDepotFile=false)
```

AST · строки 346–403

```
349 Перебор — for (const FP4Record& ClientRecord : InRecords)
351   Объявляет — const FString& ClientFileName = ClientRecord(TEXT("clientFile"));
352   Объявляет — const FString& DepotFileName = ClientRecord(TEXT("depotFile"));
353   Объявляет — const FString& Action = ClientRecord(TEXT("action"));
355   Вызывает check(ClientFileName.Len() || (bConsiderDepotFile ? DepotFileName.Len() : false))
356   Объявляет — FString FullPath = ClientFileName.Len() ? ClientFileName : (bConsiderDepotFile ? DepotFileName : FString());
357   Вызывает FPaths::NormalizeFilename(FullPath)
359   Если (Action.Len() > 0)
361     Если (IsAddAction(Action))
363       Вызывает OutResults.Add(FullPath, EPerforceState::OpenForAdd)
365     Иначе
365       Если (Action == TEXT("edit"))
367         Вызывает OutResults.Add(FullPath, EPerforceState::CheckedOut)
369       Иначе
369         Если (IsDeleteAction(Action))
371           Вызывает OutResults.Add(FullPath, EPerforceState::MarkedForDelete)
373         Иначе
373           Если (Action == TEXT("abandoned"))
375             Вызывает OutResults.Add(FullPath, EPerforceState::NotInDepot)
377           Иначе
377             Если (Action == TEXT("reverted"))
379               Объявляет — const FString& OldAction = ClientRecord(TEXT("oldAction"));
380               Если (IsAddAction(OldAction))
382                 Вызывает OutResults.Add(FullPath, EPerforceState::NotInDepot)
384               Иначе
384                 Если (OldAction == TEXT("edit"))
386                   Вызывает OutResults.Add(FullPath, EPerforceState::ReadOnly)
388                 Иначе
388                   Если (IsDeleteAction(OldAction))
390                     Вызывает OutResults.Add(FullPath, EPerforceState::ReadOnly)
393             Иначе
393               Если (Action == TEXT("branch") || Action == TEXT("integrate"))
395                 Вызывает OutResults.Add(FullPath, EPerforceState::Branched)
397               Иначе
397                 Если (Action == TEXT("cleared"))
399                   Вызывает OutResults.Add(FullPath, EPerforceState::ReadOnly)
```

<a id="sym-152586"></a>

## UpdateChangelistState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 405 · function

```
void UpdateChangelistState(FPerforceSourceControlProvider & SCCProvider,const FPerforceSourceControlChangelist & InChangelist,const TMap<FString,EPerforceState::Type> & InOperationResults)
```

AST · строки 405–434

```
407 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforce::UpdateChangelistState)
409 Если (InChangelist.IsInitialized())
411   Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = SCCProvider.GetStateInternal(InChangelist);
413   Цикл — for (TMap<FString, EPerforceState::Type>::TConstIterator It(InOperationResults); It; ++It)
415     Объявляет — TSharedPtr<FPerforceSourceControlState, ESPMode::ThreadSafe> State;
417     Выбор ветви — switch (It.Value())
419       Ветка EPerforceState::CheckedOut
420       Ветка EPerforceState::OpenForAdd
421       Ветка EPerforceState::MarkedForDelete
422       Ветка EPerforceState::Branched
423         Записывает в State значение SCCProvider.GetStateInternal(It.Key())
424         Вызывает ChangelistState->Files.Add(State.ToSharedRef())
427         Записывает в State->Changelist значение InChangelist
428         Выходит из ближайшего цикла или switch — break;
429       Ветка default
430         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-152587"></a>

## UpdateCachedStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 436 · function

```
bool UpdateCachedStates(FPerforceSourceControlProvider & SCCProvider,const TMap<FString,EPerforceState::Type> & InResults)
```

AST · строки 436–450

```
438 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforce::UpdateCachedStates)
440 Цикл — for(TMap<FString, EPerforceState::Type>::TConstIterator It(InResults); It; ++It)
442   Объявляет — TSharedRef<FPerforceSourceControlState, ESPMode::ThreadSafe> State = SCCProvider.GetStateInternal(It.Key());
443   Вызывает State->SetState(It.Value())
444   Записывает в State->TimeStamp значение FDateTime::Now()
446   Вызывает PerforceWorkersTedsUtility::UpdateEditorDataStorage(*State)
449 Возвращает InResults.Num() > 0
```

<a id="sym-152588"></a>

## CheckWorkspaceRecordSet

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 452 · function

```
bool CheckWorkspaceRecordSet(const FP4RecordSet & InRecords,TArray<FText> & OutErrorMessages,FText & OutNotificationText)
```

AST · строки 452–486

```
454 Объявляет — FString ApplicationPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ISourceControlModule::Get().GetSourceControlProjectDir()).ToLower();
455 Записывает в ApplicationPath значение ApplicationPath.Replace(TEXT("\\"), TEXT("/"))
457 Перебор — for(const auto& Record : InRecords)
459   Объявляет — FString Root = Record(TEXT("Root"));
463   Объявляет — const bool bIsNullClientRootPath = (Root == TEXT("null"));
466   Записывает в Root значение Root.Replace(TEXT("\\"), TEXT("/"))
467   Если (!Root.EndsWith(TEXT("/")))
469     Обновляет Root операцией += с TEXT("/")
472   Если (bIsNullClientRootPath || FPathViews::IsParentPathOf(Root, ApplicationPath))
474     Возвращает true
476   Иначе
478     Объявляет — const FString& Client = Record(TEXT("Client"));
479     Записывает в OutNotificationText значение FText::Format(LOCTEXT("WorkspaceError", "Workspace '{0}' with root '{1}' does not map into this project's directory '{2}'"), FText::FromString(Client), FText::FromString(Root), FText::FromString(ApplicationPath))
480     Вызывает OutErrorMessages.Add(OutNotificationText)
481     Вызывает OutErrorMessages.Add(LOCTEXT("WorkspaceHelp", "You should set your workspace up to map to a directory at or above the project's directory."))
485 Возвращает false
```

<a id="sym-152589"></a>

## AppendChangelistParameter

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 488 · function

```
bool AppendChangelistParameter(FPerforceSourceControlProvider & SCCProvider,TArray<FString> & InOutParams)
```

AST · строки 488–502

```
490 Объявляет — FPerforceSourceControlSettings& Settings = SCCProvider.AccessSettings();
492 Объявляет — const FString& ChangelistNumber = Settings.GetChangelistNumber();
493 Если ( !ChangelistNumber.IsEmpty() )
495   Вызывает InOutParams.Add(TEXT("-c"))
496   Вызывает InOutParams.Add(ChangelistNumber)
498   Возвращает true
501 Возвращает false
```

<a id="sym-152590"></a>

## FPerforceConnectWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 504 · function

```
FName FPerforceConnectWorker::GetName() const
```

AST · строки 504–507

```
506 Возвращает "Connect"
```

<a id="sym-152591"></a>

## FPerforceConnectWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 509 · function

```
bool FPerforceConnectWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 509–565

```
511 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceConnectWorker::Execute)
513 Вызывает GetSCCProvider().ResetPersistentConnection()
515 Если (InCommand.ConnectionInfo.Workspace.IsEmpty())
522   Записывает в InCommand.bCommandSuccessful значение false
523   Возвращает InCommand.bCommandSuccessful
526 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
527 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
529   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
530   Объявляет — TArray<FString> Parameters;
531   Объявляет — FP4RecordSet Records;
532   Вызывает Parameters.Add(TEXT("-o"))
533   Вызывает Parameters.Add(InCommand.ConnectionInfo.Workspace)
534   Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("client"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
538   Обновляет InCommand.bCommandSuccessful операцией &= с InCommand.ResultInfo.ErrorMessages.Num() == 0 && Records.Num() > 0 && Records[0].Contains(TEXT("Update"))
539   Если (!InCommand.bCommandSuccessful && InCommand.ResultInfo.ErrorMessages.Num() == 0)
541     Вызывает InCommand.ResultInfo.ErrorMessages.Add(LOCTEXT("InvalidWorkspace", "Invalid workspace."))
545   Если (InCommand.bCommandSuccessful)
547     Объявляет — FText Notification;
548     Записывает в InCommand.bCommandSuccessful значение CheckWorkspaceRecordSet(Records, InCommand.ResultInfo.ErrorMessages, Notification)
549     Если (!InCommand.bCommandSuccessful)
551       Вызывает check(InCommand.Operation->GetName() == GetName())
552       Объявляет — TSharedRef<FConnect, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FConnect>(InCommand.Operation);
553       Вызывает Operation->SetErrorText(Notification)
556     Вызывает GetSCCProvider().SetIsWorkspaceValidForProject(InCommand.bCommandSuccessful)
559   Если (InCommand.bCommandSuccessful)
561     Вызывает ParseRecordSet(Records, InCommand.ResultInfo.InfoMessages)
564 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152592"></a>

## FPerforceConnectWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 567 · function

```
bool FPerforceConnectWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 567–570

```
569 Возвращает true
```

<a id="sym-152593"></a>

## FPerforceCheckOutWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 572 · function

```
FName FPerforceCheckOutWorker::GetName() const
```

AST · строки 572–575

```
574 Возвращает "CheckOut"
```

<a id="sym-152594"></a>

## FPerforceCheckOutWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 577 · function

```
bool FPerforceCheckOutWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 577–606

```
579 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceCheckOutWorker::Execute)
581 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
582 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
584   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
585   Объявляет — TArray<FString> Parameters;
587   Если ((!AppendChangelistParameter(GetSCCProvider(), Parameters)) && InCommand.Changelist.IsInitialized())
589     Объявляет — FString ChangelistNumber = InCommand.Changelist.ToString();
591     Если (!ChangelistNumber.IsEmpty())
593       Вызывает Parameters.Add(TEXT("-c"))
594       Вызывает Parameters.Add(ChangelistNumber)
595       Записывает в InChangelist значение InCommand.Changelist
599   Вызывает Parameters.Append(InCommand.Files)
600   Объявляет — FP4RecordSet Records;
601   Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("edit"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
602   Вызывает ParseRecordSetForState(Records, OutResults)
605 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152595"></a>

## FPerforceCheckOutWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 608 · function

```
bool FPerforceCheckOutWorker::UpdateStates() const
```

AST · строки 608–616

```
610 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceCheckOutWorker::UpdateStates)
613 Вызывает UpdateChangelistState(GetSCCProvider(), InChangelist, OutResults)
615 Возвращает UpdateCachedStates(GetSCCProvider(), OutResults)
```

<a id="sym-152596"></a>

## FPerforceCheckInWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 618 · function

```
FName FPerforceCheckInWorker::GetName() const
```

AST · строки 618–621

```
620 Возвращает "CheckIn"
```

<a id="sym-152597"></a>

## ParseSubmitResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 623 · function

```
FText ParseSubmitResults(const FP4RecordSet & InRecords)
```

AST · строки 623–636

```
626 Перебор — for (const FP4Record& ClientRecord : InRecords)
628   Объявляет — const FString& SubmittedChange = ClientRecord(TEXT("submittedChange"));
629   Если (SubmittedChange.Len() > 0)
631     Возвращает FText::Format(LOCTEXT("SubmitMessage", "Submitted changelist {0}"), FText::FromString(SubmittedChange))
635 Возвращает LOCTEXT("SubmitMessageUnknown", "Submitted changelist")
```

<a id="sym-152598"></a>

## RunReopenCommand

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 638 · function

```
bool RunReopenCommand(FPerforceSourceControlCommand & InCommand,const TArray<FString> & InFiles,const FPerforceSourceControlChangelist & InChangelist,TArray<FString> * OutReopenedFiles=nullptr)
```

AST · строки 638–685

```
640 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforce::RunReopenCommand)
642 Объявляет — bool bCommandSuccessful = true;
644 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
645 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
647   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
650   Объявляет — const int32 BatchedCount = 100;
652   Если (OutReopenedFiles != nullptr)
654     Вызывает OutReopenedFiles->Reserve(InFiles.Num())
657   Цикл — for (int32 StartingIndex = 0; StartingIndex < InFiles.Num() && bCommandSuccessful; StartingIndex += BatchedCount)
659     Объявляет — FP4RecordSet Records;
660     Объявляет — TArray<FString> ReopenParams;
663     Вызывает ReopenParams.Add(TEXT("-c"))
664     Вызывает ReopenParams.Add(InChangelist.ToString())
666     Объявляет — int32 NextIndex = FMath::Min(StartingIndex + BatchedCount, InFiles.Num());
668     Цикл — for (int32 FileIndex = StartingIndex; FileIndex < NextIndex; FileIndex++)
670       Вызывает ReopenParams.Add(InFiles[FileIndex])
673     Записывает в bCommandSuccessful значение Connection.RunCommand(TEXT("reopen"), ReopenParams, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
674     Если (bCommandSuccessful && OutReopenedFiles != nullptr)
676       Цикл — for (int32 FileIndex = StartingIndex; FileIndex < NextIndex; FileIndex++)
678         Вызывает OutReopenedFiles->Add(InFiles[FileIndex])
684 Возвращает bCommandSuccessful
```

<a id="sym-152599"></a>

## RemoveFilesFromChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 687 · function

```
bool RemoveFilesFromChangelist(const TMap<FString,EPerforceState::Type> & Results,TSharedRef<FPerforceSourceControlChangelistState,ESPMode::ThreadSafe> & ChangelistState)
```

AST · строки 687–693

```
689 Возвращает ChangelistState->Files.RemoveAll([&Results](FSourceControlStateRef& State) -> bool { return Results.Contains(State->GetFilename()); }) > 0
```

<a id="sym-152600"></a>

## RemoveFilesFromChangelist::__anon472909000202

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 690 · function

```
bool RemoveFilesFromChangelist::__anon472909000202(FSourceControlStateRef& State)
```

Лямбда AST · строки 690–692

```
689 Захват лямбды — [&Results]
691 Возвращает Results.Contains(State->GetFilename())
```

<a id="sym-152601"></a>

## RemoveFilesFromChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 695 · function

```
bool RemoveFilesFromChangelist(const TMap<FString,EPerforceState::Type> & Results,FPerforceSourceControlProvider & SCCProvider,const FPerforceSourceControlChangelist & Changelist)
```

AST · строки 695–699

```
697 Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = SCCProvider.GetStateInternal(Changelist);
698 Возвращает RemoveFilesFromChangelist(Results, ChangelistState)
```

<a id="sym-152602"></a>

## FPerforceCheckInWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 701 · function

```
bool FPerforceCheckInWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 701–836

```
703 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceCheckInWorker::Execute)
705 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
706 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
708   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
709   Объявляет — FText CachedDescription;
711   Вызывает check(InCommand.Operation->GetName() == GetName())
712   Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FCheckIn>(InCommand.Operation);
714   Объявляет — TArray<FString> FilesToSubmit = InCommand.Files;
716   Объявляет — FPerforceSourceControlChangelist ChangeList(InCommand.Changelist);
717   Объявляет — FSourceControlChangelistStateRef ChangelistState = GetSCCProvider().GetStateInternal(InCommand.Changelist);
718   Объявляет — TArray<FString> ReopenedFiles;
720   Записывает в InCommand.bCommandSuccessful значение true
723   Если ((FilesToSubmit.Num() == 0) && (InCommand.Changelist.IsInitialized()))
725     Вызывает Algo::Transform(ChangelistState->GetFilesStates(), FilesToSubmit, [](const FSourceControlStateRef& FileState) { return FileState->GetFilename(); })
731   Если (InCommand.Changelist.IsDefault())
733     Объявляет — int32 NewChangeList = Connection.CreatePendingChangelist(Operation->GetDescription(), TArray<FString>(), FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.ResultInfo);
734     Если (NewChangeList > 0)
736       Записывает в ChangeList значение FPerforceSourceControlChangelist(NewChangeList)
737       Записывает в InCommand.bCommandSuccessful значение RunReopenCommand(InCommand, FilesToSubmit, ChangeList, &ReopenedFiles)
739     Иначе
741       Записывает в InCommand.bCommandSuccessful значение false
744   Иначе
744     Если (!Operation->GetDescription().IsEmpty())
747       Записывает в CachedDescription значение ChangelistState->GetDescriptionText()
749       Объявляет — int32 UpdatedChangelistNumber = Connection.EditPendingChangelist(Operation->GetDescription(), InCommand.Changelist.ToInt(), FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.ResultInfo);
750       Записывает в InCommand.bCommandSuccessful значение (UpdatedChangelistNumber != 0) && (UpdatedChangelistNumber == InCommand.Changelist.ToInt())
754   Если (InCommand.bCommandSuccessful)
756     Объявляет — TArray<FString> SubmitParams;
757     Объявляет — FP4RecordSet Records;
759     Если (Operation->GetKeepCheckedOut())
761       Вызывает SubmitParams.Add(TEXT("-r"))
764     Вызывает SubmitParams.Add(TEXT("-c"))
765     Вызывает SubmitParams.Add(ChangeList.ToString())
767     Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("submit"), SubmitParams, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
769     Если (InCommand.ResultInfo.HasErrors())
771       Записывает в InCommand.bCommandSuccessful значение false
774     Объявляет — const bool bMoveToError = true;
775     Вызывает RemoveRedundantInfo(InCommand, TEXT("- warning: file not mapped in stream"), bMoveToError)
777     Если (InCommand.bCommandSuccessful)
780       Объявляет — TArray<TSharedRef<ISourceControlState, ESPMode::ThreadSafe>> States;
781       Вызывает GetSCCProvider().GetState(FilesToSubmit, States, EStateCacheUsage::Use)
782       Перебор — for (const TSharedRef<ISourceControlState>& State : States)
784         Если (State->IsDeleted())
786           Вызывает GetSCCProvider().RemoveFileFromCache(State->GetFilename())
789         Если (Operation->GetKeepCheckedOut() && (State->IsAdded() || State->IsCheckedOut()))
791           Вызывает FilesToKeepCheckedOut.Emplace(State->GetFilename(), EPerforceState::CheckedOut)
795       Вызывает StaticCastSharedRef<FCheckIn>(InCommand.Operation)->SetSuccessMessage(ParseSubmitResults(Records))
797       Перебор — for (const FString& Filename : FilesToSubmit)
799         Вызывает OutResults.Add(Filename, EPerforceState::ReadOnly)
802       Записывает в InChangelist значение InCommand.Changelist
803       Записывает в OutChangelist значение ChangeList
807   Если (!InCommand.bCommandSuccessful)
810     Если (InCommand.Changelist.IsDefault())
813       Если (ReopenedFiles.Num() > 0)
815         Вызывает RunReopenCommand(InCommand, ReopenedFiles, InCommand.Changelist)
820       Объявляет — FP4RecordSet Records;
821       Объявляет — TArray<FString> ChangeParams;
822       Вызывает ChangeParams.Add(TEXT("-d"))
823       Вызывает ChangeParams.Add(ChangeList.ToString())
824       Вызывает Connection.RunCommand(TEXT("change"), ChangeParams, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
828     Иначе
828       Если ((!Operation->GetDescription().IsEmpty()) && (!CachedDescription.IsEmpty()))
830         Вызывает Connection.EditPendingChangelist(CachedDescription, InCommand.Changelist.ToInt(), FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.ResultInfo)
835 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152603"></a>

## FPerforceCheckInWorker::Execute::__anon472909000302

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 726 · function

```
FPerforceCheckInWorker::Execute::__anon472909000302(const FSourceControlStateRef& FileState)
```

Лямбда AST · строки 726–728

```
725 Захват лямбды — []
727 Возвращает FileState->GetFilename()
```

<a id="sym-152604"></a>

## FPerforceCheckInWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 838 · function

```
bool FPerforceCheckInWorker::UpdateStates() const
```

AST · строки 838–866

```
840 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceCheckInWorker::UpdateStates)
842 Объявляет — bool bUpdatedStates = UpdateCachedStates(GetSCCProvider(), OutResults);
843 Объявляет — bool bUpdatedChangelistStates = false;
845 Если (!OutChangelist.IsDefault())
848   Записывает в bUpdatedChangelistStates значение GetSCCProvider().RemoveChangelistFromCache(OutChangelist)
851   Если (InChangelist.IsDefault())
853     Записывает в bUpdatedChangelistStates значение RemoveFilesFromChangelist(OutResults, GetSCCProvider(), InChangelist)
857   Если (!FilesToKeepCheckedOut.IsEmpty())
859     Вызывает UpdateChangelistState(GetSCCProvider(), FPerforceSourceControlChangelist::DefaultChangelist, FilesToKeepCheckedOut)
860     Вызывает UpdateCachedStates(GetSCCProvider(), FilesToKeepCheckedOut)
861     Записывает в bUpdatedChangelistStates значение true
865 Возвращает (bUpdatedStates || bUpdatedChangelistStates)
```

<a id="sym-152605"></a>

## FPerforceGetFileListWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 868 · function

```
FName FPerforceGetFileListWorker::GetName() const
```

AST · строки 868–871

```
870 Возвращает "GetFileList"
```

<a id="sym-152606"></a>

## AppendMaskParameter

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 873 · function

```
void AppendMaskParameter(TArray<FString> & InOutParams)
```

AST · строки 873–879

```
875 Цикл — for (int i = 0; i < InOutParams.Num(); ++i)
877   Обновляет InOutParams[i] операцией += с TEXT("/...")
```

<a id="sym-152607"></a>

## FPerforceGetFileListWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 881 · function

```
bool FPerforceGetFileListWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 881–920

```
883 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceGetFileListWorker::Execute)
885 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
886 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
888   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
889   Объявляет — TSharedRef<FGetFileList, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FGetFileList>(InCommand.Operation);
891   Объявляет — TArray<FString> Parameters;
892   Если (!Operation->GetIncludeDeleted())
894     Вызывает Parameters.Add(TEXT("-e"))
896   Вызывает Parameters.Append(InCommand.Files)
897   Если (Operation->GetMethodUsed() == FGetFileList::FolderSearch)
899     Вызывает AppendMaskParameter(Parameters)
901   Объявляет — FP4RecordSet Records;
902   Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("files"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
903   Если (Operation->ShouldBeQuiet())
905     Вызывает RemoveRedundantErrors(InCommand, TEXT(" - no such file(s)."), false)
907   Объявляет — bool bConsiderDepotFiles = Operation->GetMethodUsed() == FGetFileList::FileRegexSearch;
908   Вызывает ParseRecordSetForState(Records, OutResults, bConsiderDepotFiles)
910   Объявляет — TArray<FString> FilesList;
911   Вызывает FilesList.Reserve(OutResults.Num())
912   Перебор — for (const auto& Pair : OutResults)
914     Вызывает FilesList.Add(Pair.Key)
916   Вызывает Operation->SetFilesList(MoveTemp(FilesList))
919 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152608"></a>

## FPerforceGetFileListWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 922 · function

```
bool FPerforceGetFileListWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 922–925

```
924 Возвращает false
```

<a id="sym-152609"></a>

## FPerforceMarkForAddWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 927 · function

```
FName FPerforceMarkForAddWorker::GetName() const
```

AST · строки 927–930

```
929 Возвращает "MarkForAdd"
```

<a id="sym-152610"></a>

## FPerforceMarkForAddWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 932 · function

```
bool FPerforceMarkForAddWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 932–990

```
934 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceMarkForAddWorker::Execute)
937 Если (InCommand.Files.IsEmpty())
939   Возвращает true
946 Объявляет — bool bHasMissingFiles = false;
947 Перебор — for(const FString& FileToAdd : InCommand.Files)
949   Если (!IFileManager::Get().FileExists(*FileToAdd))
951     Записывает в bHasMissingFiles значение true
952     Вызывает InCommand.ResultInfo.ErrorMessages.Add(FText::Format(LOCTEXT("Error_FailedToMarkFileForAdd_FileMissing", "Failed mark the file '{0}' for add. The file doesn't exist on disk."), FText::FromString(FileToAdd)))
955 Если (bHasMissingFiles)
957   Записывает в InCommand.bCommandSuccessful значение false
958   Возвращает false
961 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
962 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
964   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
965   Объявляет — TArray<FString> Parameters;
966   Объявляет — FP4RecordSet Records;
968   Если (InCommand.Changelist.IsInitialized())
970     Объявляет — FString ChangelistNumber = InCommand.Changelist.ToString();
972     Если (!ChangelistNumber.IsEmpty())
974       Вызывает Parameters.Add(TEXT("-c"))
975       Вызывает Parameters.Add(ChangelistNumber)
976       Записывает в InChangelist значение InCommand.Changelist
980   Вызывает AppendChangelistParameter(GetSCCProvider(), Parameters)
981   Вызывает Parameters.Append(InCommand.Files)
983   Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("add"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
984   Вызывает ParseRecordSetForState(Records, OutResults)
986   Объявляет — const bool bMoveToError = true;
987   Вызывает RemoveRedundantInfo(InCommand, TEXT("- ignored file can't be added."), bMoveToError)
989 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152611"></a>

## FPerforceMarkForAddWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 992 · function

```
bool FPerforceMarkForAddWorker::UpdateStates() const
```

AST · строки 992–999

```
994 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceMarkForAddWorker::UpdateStates)
996 Вызывает UpdateChangelistState(GetSCCProvider(), InChangelist, OutResults)
998 Возвращает UpdateCachedStates(GetSCCProvider(), OutResults)
```

<a id="sym-152612"></a>

## FPerforceDeleteWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1001 · function

```
FName FPerforceDeleteWorker::GetName() const
```

AST · строки 1001–1004

```
1003 Возвращает "Delete"
```

<a id="sym-152613"></a>

## FPerforceDeleteWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1006 · function

```
bool FPerforceDeleteWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 1006–1035

```
1008 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceDeleteWorker::Execute)
1010 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
1011 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
1013   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
1014   Объявляет — TArray<FString> Parameters;
1016   Если ((!AppendChangelistParameter(GetSCCProvider(), Parameters)) && InCommand.Changelist.IsInitialized())
1018     Объявляет — FString ChangelistNumber = InCommand.Changelist.ToString();
1020     Если (!ChangelistNumber.IsEmpty())
1022       Вызывает Parameters.Add(TEXT("-c"))
1023       Вызывает Parameters.Add(ChangelistNumber)
1024       Записывает в Changelist значение InCommand.Changelist
1028   Вызывает Parameters.Append(InCommand.Files)
1030   Объявляет — FP4RecordSet Records;
1031   Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("delete"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
1032   Вызывает ParseRecordSetForState(Records, OutResults)
1034 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152614"></a>

## FPerforceDeleteWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1037 · function

```
bool FPerforceDeleteWorker::UpdateStates() const
```

AST · строки 1037–1045

```
1039 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceDeleteWorker::UpdateStates)
1042 Вызывает UpdateChangelistState(GetSCCProvider(), Changelist, OutResults)
1044 Возвращает UpdateCachedStates(GetSCCProvider(), OutResults)
```

<a id="sym-152615"></a>

## FPerforceRevertWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1047 · function

```
FName FPerforceRevertWorker::GetName() const
```

AST · строки 1047–1050

```
1049 Возвращает "Revert"
```

<a id="sym-152616"></a>

## FPerforceRevertWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1052 · function

```
bool FPerforceRevertWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 1052–1107

```
1054 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceRevertWorker::Execute)
1056 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
1057 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
1059   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
1060   Объявляет — TArray<FString> Parameters;
1062   Если (InCommand.Changelist.IsInitialized())
1064     Вызывает Parameters.Add(TEXT("-c"))
1065     Вызывает Parameters.Add(InCommand.Changelist.ToString())
1067   Иначе
1069     Вызывает AppendChangelistParameter(GetSCCProvider(), Parameters)
1072   Объявляет — TSharedRef<FRevert> RevertOperation = StaticCastSharedRef<FRevert>(InCommand.Operation);
1074   Если (RevertOperation->IsSoftRevert())
1076     Вызывает Parameters.Add(TEXT("-k"))
1078   Иначе
1078     Если (RevertOperation->ShouldDeleteNewFiles())
1080       Вызывает Parameters.Add(TEXT("-w"))
1083   Если (InCommand.Files.Num() != 0)
1085     Вызывает Parameters.Append(InCommand.Files)
1087   Иначе
1087     Если (InCommand.Changelist.IsInitialized())
1089       Вызывает Parameters.Add(TEXT("//..."))
1092   Объявляет — FP4RecordSet Records;
1093   Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("revert"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
1094   Вызывает ParseRecordSetForState(Records, OutResults)
1096   Цикл — for (TMap<FString, EPerforceState::Type>::TConstIterator It(OutResults); It; ++It)
1098     Если (It->Value == EPerforceState::MarkedForDelete)
1100       Вызывает RevertOperation->AddDeletedFile(It->Key)
1104   Записывает в ChangelistToUpdate значение InCommand.Changelist
1106 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152617"></a>

## FPerforceRevertWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1109 · function

```
bool FPerforceRevertWorker::UpdateStates() const
```

AST · строки 1109–1127

```
1111 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceRevertWorker::UpdateStates)
1113 Объявляет — bool bUpdatedCachedStates = UpdateCachedStates(GetSCCProvider(), OutResults);
1114 Объявляет — bool bUpdatedChangelists = false;
1116 Записывает в bUpdatedChangelists значение ChangelistToUpdate.IsInitialized() && RemoveFilesFromChangelist(OutResults, GetSCCProvider(), ChangelistToUpdate)
1119 Цикл — for (TMap<FString, EPerforceState::Type>::TConstIterator It(OutResults); It; ++It)
1121   Объявляет — TSharedRef<FPerforceSourceControlState, ESPMode::ThreadSafe> State = GetSCCProvider().GetStateInternal(It.Key());
1123   Обновляет bUpdatedChangelists операцией |= с State->Changelist.IsInitialized() && RemoveFilesFromChangelist(OutResults, GetSCCProvider(), State->Changelist)
1126 Возвращает bUpdatedCachedStates || bUpdatedChangelists
```

<a id="sym-152618"></a>

## FPerforceSyncWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1129 · function

```
FName FPerforceSyncWorker::GetName() const
```

AST · строки 1129–1132

```
1131 Возвращает "Sync"
```

<a id="sym-152619"></a>

## ParseSyncResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1134 · function

```
void ParseSyncResults(const FP4RecordSet & InRecords,TMap<FString,EPerforceState::Type> & OutResults)
```

AST · строки 1134–1154

```
1137 Перебор — for (const FP4Record& ClientRecord : InRecords)
1139   Объявляет — const FString& FileName = ClientRecord(TEXT("clientFile"));
1140   Объявляет — const FString& Action = ClientRecord(TEXT("action"));
1142   Вызывает check(FileName.Len())
1143   Объявляет — FString FullPath(FileName);
1144   Вызывает FPaths::NormalizeFilename(FullPath)
1146   Если (Action.Len() > 0)
1148     Если (Action == TEXT("updated") || (Action == TEXT("refreshed")))
1150       Вызывает OutResults.Add(FullPath, EPerforceState::ReadOnly)
```

<a id="sym-152620"></a>

## FPerforceSyncWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1156 · function

```
bool FPerforceSyncWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 1156–1218

```
1158 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceSyncWorker::Execute)
1160 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
1161 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
1163   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
1165   Объявляет — TSharedRef<FSync, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FSync>(InCommand.Operation);
1166   Объявляет — TArray<FString> Parameters;
1168   Если (Operation->IsForced())
1170     Вызывает Parameters.Add(TEXT("-f"))
1173   Объявляет — const FString& Revision = Operation->GetRevision();
1176   Перебор — for (FString FileName : InCommand.Files)
1178     Если (FileName.EndsWith(TEXT("/")))
1180       Обновляет FileName операцией += с TEXT("...")
1183     Если (Operation->IsHeadRevisionFlagSet())
1185       Обновляет FileName операцией += с TEXT("#head")
1187     Иначе
1187       Если (Operation->IsLastSyncedFlagSet())
1189         Объявляет — TSharedRef<FPerforceSourceControlState, ESPMode::ThreadSafe> State = GetSCCProvider().GetStateInternal(FileName);
1191         Если (State->LocalRevNumber == ISourceControlState::INVALID_REVISION)
1193           Объявляет — const FString ErrorMsg = FString::Format(TEXT("Cached state of {0} is missing. Please refresh and try again."), {FileName});
1195           Вызывает InCommand.ResultInfo.ErrorMessages.Add(FText::FromString(ErrorMsg))
1196           Записывает в InCommand.bCommandSuccessful значение false
1198           Возвращает InCommand.bCommandSuccessful
1201         Обновляет FileName операцией += с FString::Format(TEXT("#{0}"), { State->LocalRevNumber })
1203       Иначе
1203         Если (!Revision.IsEmpty())
1205           Обновляет FileName операцией += с FString::Printf(TEXT("#%s"), *Revision)
1208     Вызывает Parameters.Add(MoveTemp(FileName))
1211   Объявляет — FP4RecordSet Records;
1212   Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("sync"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
1213   Вызывает ParseSyncResults(Records, OutResults)
1215   Вызывает RemoveRedundantErrors(InCommand, TEXT("file(s) up-to-date"))
1217 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152621"></a>

## FPerforceSyncWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1220 · function

```
bool FPerforceSyncWorker::UpdateStates() const
```

AST · строки 1220–1225

```
1222 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceSyncWorker::UpdateStates)
1224 Возвращает UpdateCachedStates(GetSCCProvider(), OutResults)
```

<a id="sym-152622"></a>

## ParseBranchModificationResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1227 · function

```
void ParseBranchModificationResults(const FP4RecordSet & InRecords,const TArray<FText> & ErrorMessages,const TArray<FString> & ContentRoots,TMap<FString,FBranchModification> & BranchModifications)
```

AST · строки 1227–1317

```
1229 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforce::ParseBranchModificationResults)
1231 Перебор — for (const FP4Record& ClientRecord : InRecords)
1233   Объявляет — const FString& DepotFileName = ClientRecord(TEXT("depotFile"));
1234   Объявляет — const FString& ClientFileName = ClientRecord(TEXT("clientFile"));
1235   Объявляет — const FString& HeadAction = ClientRecord(TEXT("headAction"));
1236   Объявляет — int64 HeadModTime = FCString::Atoi64(*ClientRecord(TEXT("headModTime")));
1237   Объявляет — int64 HeadTime = FCString::Atoi64(*ClientRecord(TEXT("headTime")));
1238   Объявляет — int32 HeadChange = FCString::Atoi(*ClientRecord(TEXT("headChange")));
1242   Если (HeadAction == TEXT("add"))
1244     Переходит к следующей итерации — continue;
1248   Объявляет — FString CurrentBranch(TEXT("*CurrentBranch"));
1249   Объявляет — FString Branch, BranchFile;
1250   Перебор — for (const FString& ContentRoot : ContentRoots)
1252     Если (DepotFileName.Split(ContentRoot, &Branch, &BranchFile))
1255       Вызывает Branch.RemoveFromEnd(FString(TEXT("/")))
1256       Вызывает BranchFile.RemoveFromStart(FString(TEXT("/")))
1258       Выходит из ближайшего цикла или switch — break;
1262   Если (!Branch.Len() || !BranchFile.Len())
1264     Переходит к следующей итерации — continue;
1267   Если (ClientFileName.Len())
1269     Записывает в Branch значение CurrentBranch
1273   Если (!HeadModTime)
1275     Записывает в HeadModTime значение HeadTime
1279   Если (BranchModifications.Contains(BranchFile))
1281     Объявляет — FBranchModification& BranchModification = BranchModifications[BranchFile];
1283     Если (BranchModification.ModTime == HeadModTime)
1286       Если (BranchModification.BranchName == CurrentBranch && Branch != CurrentBranch)
1288         Переходит к следующей итерации — continue;
1292       Если (BranchModification.Action == TEXT("edit"))
1294         Переходит к следующей итерации — continue;
1299     Если (HeadAction == TEXT("delete") && BranchModification.ChangeList > HeadChange)
1301       Переходит к следующей итерации — continue;
1304     Если (BranchModification.ModTime <= HeadModTime)
1306       Записывает в BranchModification.ModTime значение HeadModTime
1307       Записывает в BranchModification.BranchName значение Branch
1308       Записывает в BranchModification.Action значение HeadAction
1309       Записывает в BranchModification.ChangeList значение HeadChange
1312   Иначе
1314     Вызывает BranchModifications.Add(BranchFile, FBranchModification(Branch, BranchFile, HeadAction, HeadChange, HeadModTime))
```

<a id="sym-152623"></a>

## ParseUpdateStatusResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1319 · function

```
void ParseUpdateStatusResults(const FP4RecordSet & InRecords,const TArray<FText> & ErrorMessages,TArray<FPerforceSourceControlState> & OutStates,const TArray<FString> & ContentRoots,TMap<FString,FBranchModification> & BranchModifications)
```

AST · строки 1319–1654

```
1321 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceUpdateStatusWorker::ParseUpdateStatusResults)
1324 Перебор — for (const FP4Record& ClientRecord : InRecords)
1326   Объявляет — const FString& ClientFile = ClientRecord(TEXT("clientFile"));
1327   Если (ClientFile.Len())
1330     Переходит к следующей итерации — continue;
1334   Объявляет — const FString& DepotFileName = ClientRecord(TEXT("depotFile"));
1335   Объявляет — const FString& OtherOpen = ClientRecord(TEXT("otherOpen"));
1337   Объявляет — FString Branch;
1338   Объявляет — FString FileName(ClientFile);
1339   Перебор — for (const FString& ContentRoot : ContentRoots)
1341     Если (DepotFileName.Split(ContentRoot, &Branch, &FileName))
1344       Вызывает Branch.RemoveFromEnd(FString(TEXT("/")))
1345       Вызывает FileName.RemoveFromStart(FString(TEXT("/")))
1348       Если (FileName.Len() && !BranchModifications.Contains(FileName))
1350         Вызывает BranchModifications.Add(FileName, FBranchModification(Branch, FileName, FString(TEXT("none")), 0, 0))
1353       Выходит из ближайшего цикла или switch — break;
1357   Если (!FileName.Len())
1360     Переходит к следующей итерации — continue;
1364   Объявляет — FBranchModification& BranchModification = BranchModifications[FileName];
1366   Если (OtherOpen.Len())
1368     Вызывает BranchModification.CheckedOutBranches.AddUnique(Branch)
1370     Объявляет — int32 OtherOpenNum = FCString::Atoi(*OtherOpen);
1371     Цикл — for (int32 OpenIdx = 0; OpenIdx < OtherOpenNum; ++OpenIdx)
1373       Объявляет — const FString OtherOpenRecordKey = FString::Printf(TEXT("otherOpen%d"), OpenIdx);
1374       Объявляет — const FString& OtherOpenRecordValue = ClientRecord(OtherOpenRecordKey);
1376       Объявляет — int32 AtIndex = OtherOpenRecordValue.Find(TEXT("@"));
1377       Объявляет — FString OtherOpenUser = AtIndex == INDEX_NONE ? FString(TEXT("")) : OtherOpenRecordValue.Left(AtIndex);
1378       Обновляет BranchModification.OtherUserCheckedOut операцией += с OtherOpenUser + TEXT(" @ ") + Branch
1380       Если (OpenIdx < OtherOpenNum - 1)
1382         Обновляет BranchModification.OtherUserCheckedOut операцией += с TEXT(", ")
1389 Перебор — for (const FP4Record& ClientRecord : InRecords)
1391   Объявляет — const FString& FileName = ClientRecord(TEXT("clientFile"));
1392   Объявляет — const FString& DepotFileName = ClientRecord(TEXT("depotFile"));
1393   Объявляет — const FString& Changelist = ClientRecord(TEXT("change"));
1394   Объявляет — const FString& HeadRev = ClientRecord(TEXT("headRev"));
1395   Объявляет — const FString& HaveRev = ClientRecord(TEXT("haveRev"));
1396   Объявляет — const FString& OtherOpen = ClientRecord(TEXT("otherOpen"));
1397   Объявляет — const FString& OpenType = ClientRecord(TEXT("type"));
1398   Объявляет — const FString& HeadAction = ClientRecord(TEXT("headAction"));
1399   Объявляет — const FString& Action = ClientRecord(TEXT("action"));
1400   Объявляет — const FString& HeadType = ClientRecord(TEXT("headType"));
1401   Объявляет — const FString& Digest = ClientRecord(TEXT("digest"));
1402   Объявляет — const bool bUnresolved = ClientRecord.Contains(TEXT("unresolved"));
1404   Если (!FileName.Len())
1407     Переходит к следующей итерации — continue;
1410   Объявляет — FString FullPath(FileName);
1411   Вызывает FPaths::NormalizeFilename(FullPath)
1413   Вызывает OutStates.Add(FPerforceSourceControlState(FullPath))
1414   Объявляет — FPerforceSourceControlState& State = OutStates.Last();
1415   Записывает в State.DepotFilename значение DepotFileName
1417   Объявляет — FString Branch;
1418   Объявляет — FString BranchFile;
1420   Перебор — for (const FString& ContentRoot : ContentRoots)
1422     Если (DepotFileName.Split(ContentRoot, &Branch, &BranchFile))
1425       Вызывает Branch.RemoveFromEnd(FString(TEXT("/")))
1426       Вызывает BranchFile.RemoveFromStart(FString(TEXT("/")))
1428       Выходит из ближайшего цикла или switch — break;
1432   Записывает в State.State значение EPerforceState::ReadOnly
1433   Если (Action.Len() > 0 && IsAddAction(Action))
1435     Записывает в State.State значение EPerforceState::OpenForAdd
1437   Иначе
1437     Если (Action.Len() > 0 && IsDeleteAction(Action))
1439       Записывает в State.State значение EPerforceState::MarkedForDelete
1441     Иначе
1441       Если (OpenType.Len() > 0)
1443         Если (Action.Len() > 0 && (Action == TEXT("branch") || Action == TEXT("integrate")))
1445           Записывает в State.State значение EPerforceState::Branched
1447         Иначе
1449           Записывает в State.State значение EPerforceState::CheckedOut
1452       Иначе
1452         Если (OtherOpen.Len() > 0)
1455           Объявляет — int32 OtherOpenNum = FCString::Atoi(*OtherOpen);
1456           Цикл — for ( int32 OpenIdx = 0; OpenIdx < OtherOpenNum; ++OpenIdx )
1458             Объявляет — const FString OtherOpenRecordKey = FString::Printf(TEXT("otherOpen%d"), OpenIdx);
1459             Объявляет — const FString& OtherOpenRecordValue = ClientRecord(OtherOpenRecordKey);
1461             Объявляет — int32 AtIndex = OtherOpenRecordValue.Find(TEXT("@"));
1462             Объявляет — FString OtherOpenUser = AtIndex == INDEX_NONE ? FString(TEXT("")) : OtherOpenRecordValue.Left(AtIndex);
1463             Обновляет State.OtherUserCheckedOut операцией += с OtherOpenUser + TEXT(" @ ") + Branch
1465             Если (OpenIdx < OtherOpenNum - 1)
1467               Обновляет State.OtherUserCheckedOut операцией += с TEXT(", ")
1472           Вызывает State.CheckedOutBranches.AddUnique(FEngineVersion::Current().GetBranch())
1474           Записывает в State.State значение EPerforceState::CheckedOutOther
1477         Иначе
1477           Если (HeadAction.Len() > 0 && HeadAction == TEXT("delete"))
1479             Записывает в State.State значение EPerforceState::NotInDepot
1482   Если (Changelist.Len() > 0 && Changelist != TEXT("default"))
1484     Записывает в State.Changelist значение FPerforceSourceControlChangelist(FCString::Atoi(*Changelist))
1486   Иначе
1488     Записывает в State.Changelist значение FPerforceSourceControlChangelist::DefaultChangelist
1491   Записывает в State.HeadBranch значение TEXT("*CurrentBranch")
1492   Записывает в State.HeadAction значение HeadAction
1493   Записывает в State.HeadModTime значение FCString::Atoi64(*ClientRecord(TEXT("headModTime")))
1494   Записывает в State.HeadChangeList значение FCString::Atoi(*ClientRecord(TEXT("headChange")))
1496   Если (BranchModifications.Contains(BranchFile))
1498     Объявляет — const FBranchModification& BranchModification = BranchModifications[BranchFile];
1500     Если (BranchModification.BranchName.Len())
1502       Объявляет — bool Skip = false;
1505       Если (BranchModification.Action == TEXT("delete") && BranchModification.ChangeList < State.HeadChangeList)
1507         Записывает в Skip значение true
1511       Если (BranchModification.ModTime <= State.HeadModTime)
1513         Записывает в Skip значение true
1516       Если (!Skip)
1518         Записывает в State.HeadBranch значение BranchModification.BranchName
1519         Записывает в State.HeadAction значение BranchModification.Action
1520         Записывает в State.HeadModTime значение BranchModification.ModTime
1521         Записывает в State.HeadChangeList значение BranchModification.ChangeList
1526     Если (BranchModification.CheckedOutBranches.Num())
1528       Обновляет State.OtherUserBranchCheckedOuts операцией += с BranchModification.OtherUserCheckedOut
1530       Перебор — for (auto& OtherBranch : BranchModification.CheckedOutBranches)
1532         Вызывает State.CheckedOutBranches.AddUnique(OtherBranch)
1537   Если (HeadRev.Len() > 0 && HaveRev.Len() > 0)
1539     Вызывает TTypeFromString<int>::FromString(State.DepotRevNumber, *HeadRev)
1540     Вызывает TTypeFromString<int>::FromString(State.LocalRevNumber, *HaveRev)
1541     Если ( bUnresolved )
1543       Объявляет — int32 ResolveActionNumber = 0;
1544       Цикл — for (;;)
1547         Объявляет — FString VarName = FString::Printf(TEXT("resolveAction%d"), ResolveActionNumber);
1548         Если (!ClientRecord.Contains(*VarName))
1551           Если (ResolveActionNumber == 0)
1553             Объявляет — FTSMessageLog SourceControlLog("SourceControl");
1554             Вызывает SourceControlLog.Error(FText::Format(LOCTEXT("P4Operation_ResolveWithoutAction", "Resolve is pending but no resolve actions for file {0}"), FText::FromString(FileName)))
1556           Выходит из ближайшего цикла или switch — break;
1559         Записывает в VarName значение FString::Printf(TEXT("resolveBaseFile%d"), ResolveActionNumber)
1560         Объявляет — const FString& ResolveBaseFile = ClientRecord(VarName);
1561         Записывает в VarName значение FString::Printf(TEXT("resolveFromFile%d"), ResolveActionNumber)
1562         Объявляет — const FString& ResolveFromFile = ClientRecord(VarName);
1564         Если (ResolveFromFile != ResolveBaseFile)
1566           Объявляет — FTSMessageLog SourceControlLog("SourceControl");
1567           Вызывает SourceControlLog.Error(FText::Format(LOCTEXT("P4Operation_UnsupportedCrossFileMerge", "Text cannot resolve {0} with {1}, we do not support cross file merging"), FText::FromString(ResolveBaseFile), FText::FromString(ResolveFromFile)))
1568           Выходит из ближайшего цикла или switch — break;
1571         Записывает в VarName значение FString::Printf(TEXT("resolveBaseRev%d"), ResolveActionNumber)
1572         Объявляет — const FString& ResolveBaseRev = ClientRecord(VarName);
1574         Записывает в VarName значение FString::Printf(TEXT("resolveEndFromRev%d"), ResolveActionNumber)
1575         Объявляет — const FString& ResolveEndFromRev = ClientRecord(VarName);
1577         Записывает в State.PendingResolveInfo.BaseFile значение ResolveBaseFile
1578         Записывает в State.PendingResolveInfo.BaseRevision значение ResolveBaseRev
1579         Записывает в State.PendingResolveInfo.RemoteFile значение ResolveFromFile
1580         Записывает в State.PendingResolveInfo.RemoteRevision значение ResolveEndFromRev
1582         Операция — ++ResolveActionNumber
1588   Записывает в State.bBinary значение false
1589   Если (HeadType.Len() > 0 && HeadType.Contains(TEXT("binary")))
1591     Записывает в State.bBinary значение true
1595   Записывает в State.bExclusiveCheckout значение false
1596   Если (HeadType.Len() > 0 && HeadType.Contains(TEXT("+l")))
1598     Записывает в State.bExclusiveCheckout значение true
1603 Перебор — for (const FText& Error : ErrorMessages)
1606   Объявляет — const int32 NoSuchFilePos = Error.ToString().Find(TEXT(" - no such file(s).\n"), ESearchCase::IgnoreCase, ESearchDir::FromStart);
1607   Если (NoSuchFilePos != INDEX_NONE)
1610     Объявляет — FString FullPath(Error.ToString().Left(NoSuchFilePos));
1611     Вызывает FPaths::NormalizeFilename(FullPath)
1612     Вызывает OutStates.Add(FPerforceSourceControlState(FullPath))
1613     Объявляет — FPerforceSourceControlState& State = OutStates.Last();
1614     Записывает в State.State значение EPerforceState::NotInDepot
1618   Объявляет — const int32 ProtectedPos = Error.ToString().Find(TEXT(" - protected namespace - access denied.\n"), ESearchCase::IgnoreCase, ESearchDir::FromStart);
1619   Если (ProtectedPos != INDEX_NONE)
1622     Объявляет — FString FullPath(Error.ToString().Left(ProtectedPos));
1623     Вызывает FPaths::NormalizeFilename(FullPath)
1624     Вызывает OutStates.Add(FPerforceSourceControlState(FullPath))
1625     Объявляет — FPerforceSourceControlState& State = OutStates.Last();
1626     Записывает в State.State значение EPerforceState::NotInDepot
1630   Объявляет — const int32 NotUnderClientRootPos = Error.ToString().Find(TEXT("' is not under client's root"), ESearchCase::IgnoreCase, ESearchDir::FromStart);
1631   Если (NotUnderClientRootPos != INDEX_NONE)
1634     Объявляет — static const FString Prefix(TEXT("Path \'"));
1635     Объявляет — FString FullPath(Error.ToString().Mid(Prefix.Len(), NotUnderClientRootPos - Prefix.Len()));
1636     Вызывает FPaths::NormalizeFilename(FullPath)
1637     Вызывает OutStates.Add(FPerforceSourceControlState(FullPath))
1638     Объявляет — FPerforceSourceControlState& State = OutStates.Last();
1639     Записывает в State.State значение EPerforceState::NotUnderClientRoot
1643   Объявляет — const int32 NotInClientViewPos = Error.ToString().Find(TEXT(" - file(s) not in client view"), ESearchCase::IgnoreCase, ESearchDir::FromStart);
1644   Если (NotInClientViewPos != INDEX_NONE)
1647     Объявляет — FString FullPath(Error.ToString().Left(NotInClientViewPos));
1648     Вызывает FPaths::NormalizeFilename(FullPath)
1649     Вызывает OutStates.Add(FPerforceSourceControlState(FullPath))
1650     Объявляет — FPerforceSourceControlState& State = OutStates.Last();
1651     Записывает в State.State значение EPerforceState::NotUnderClientRoot
```

<a id="sym-152624"></a>

## ParseOpenedResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1656 · function

```
void ParseOpenedResults(const FP4RecordSet & InRecords,const FString & ClientName,const FString & ClientRoot,TArray<FPerforceSourceControlState> & OutResults)
```

AST · строки 1656–1733

```
1659 Перебор — for (const FP4Record& ClientRecord : InRecords)
1661   Объявляет — const FString& ClientFileName = ClientRecord(TEXT("clientFile"));
1662   Вызывает check(ClientFileName.Len() > 0)
1665   Объявляет — FString FullPath = ClientFileName;
1666   Объявляет — const FString PathRoot = FString::Printf(TEXT("//%s/"), *ClientName);
1668   Если (FullPath.StartsWith(PathRoot))
1670     Объявляет — const bool bIsNullClientRootPath = (ClientRoot == TEXT("null"));
1671     Если ( bIsNullClientRootPath )
1675       Вызывает FullPath.RightChopInline(PathRoot.Len(), EAllowShrinking::No)
1677     Иначе
1680       Записывает в FullPath значение FullPath.Replace(*PathRoot, *ClientRoot)
1683   Иначе
1686     Переходит к следующей итерации — continue;
1692   Объявляет — FPerforceSourceControlState& OutState = OutResults.Emplace_GetRef(FullPath);
1693   Записывает в OutState.DepotFilename значение ClientRecord(TEXT("depotFile"))
1695   Объявляет — const FString& Action = ClientRecord(TEXT("action"));
1696   Если (Action.Len() > 0)
1698     Если (IsAddAction(Action))
1700       Записывает в OutState.State значение EPerforceState::OpenForAdd
1702     Иначе
1702       Если (Action == TEXT("edit"))
1704         Записывает в OutState.State значение EPerforceState::CheckedOut
1706       Иначе
1706         Если (IsDeleteAction(Action))
1708           Записывает в OutState.State значение EPerforceState::MarkedForDelete
1710         Иначе
1710           Если (Action == TEXT("branch") || Action == TEXT("integrate"))
1712             Записывает в OutState.State значение EPerforceState::Branched
1716   Объявляет — const FString& Changelist = ClientRecord(TEXT("change"));
1717   Если (Changelist.Len() > 0 && Changelist != TEXT("default"))
1719     Записывает в OutState.Changelist значение FPerforceSourceControlChangelist(FCString::Atoi(*Changelist))
1721   Иначе
1723     Записывает в OutState.Changelist значение FPerforceSourceControlChangelist::DefaultChangelist
1726   Объявляет — const FString& Type = ClientRecord(TEXT("type"));
1727   Если (Type.Len() > 0)
1729     Записывает в OutState.bBinary значение Type.Contains(TEXT("binary"))
1730     Записывает в OutState.bExclusiveCheckout значение Type.Contains(TEXT("+l"))
```

<a id="sym-152625"></a>

## ParseOpenedResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1735 · function

```
void ParseOpenedResults(const FP4RecordSet & InRecords,const FString & ClientName,const FString & ClientRoot,TMap<FString,EPerforceState::Type> & OutResults)
```

AST · строки 1735–1745

```
1737 Объявляет — TArray<FPerforceSourceControlState> TemporaryStates;
1738 Вызывает ParseOpenedResults(InRecords, ClientName, ClientRoot, TemporaryStates)
1740 Перебор — for (const FPerforceSourceControlState& FileState : TemporaryStates)
1742   Если (FileState.State != EPerforceState::DontCare)
1743     Вызывает OutResults.Add(FileState.LocalFilename, FileState.State)
```

<a id="sym-152626"></a>

## ParseShelvedResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1747 · function

```
void ParseShelvedResults(const FP4RecordSet & InRecords,TMap<FString,EPerforceState::Type> & OutResults)
```

AST · строки 1747–1775

```
1750 Перебор — for (const FP4Record& Record : InRecords)
1752   Объявляет — const FString& DepotFileName = Record(TEXT("depotFile"));
1753   Объявляет — const FString& Action = Record(TEXT("action"));
1755   Если (Action.Len() > 0 && DepotFileName.Len() > 0)
1757     Если (IsAddAction(Action))
1759       Вызывает OutResults.Add(DepotFileName, EPerforceState::OpenForAdd)
1761     Иначе
1761       Если (Action == TEXT("edit"))
1763         Вызывает OutResults.Add(DepotFileName, EPerforceState::CheckedOut)
1765       Иначе
1765         Если (IsDeleteAction(Action))
1767           Вызывает OutResults.Add(DepotFileName, EPerforceState::MarkedForDelete)
1769         Иначе
1769           Если (Action == TEXT("branch") || Action == TEXT("integrate"))
1771             Вызывает OutResults.Add(DepotFileName, EPerforceState::Branched)
```

<a id="sym-152627"></a>

## ParseShelvedChangelistResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1777 · function

```
void ParseShelvedChangelistResults(const FP4RecordSet & InRecords,TMap<FString,EPerforceState::Type> & OutResults)
```

AST · строки 1777–1811

```
1780 Вызывает check(InRecords.Num() == 1)
1781 Объявляет — const FP4Record& Record = InRecords[0];
1783 Цикл — for (int32 FileIndex = 0;; ++FileIndex)
1785   Объявляет — const FString& DepotFileName = Record(FString::Printf(TEXT("depotFile%d"), FileIndex));
1786   Объявляет — const FString& Action = Record(FString::Printf(TEXT("action%d"), FileIndex));
1788   Если (DepotFileName.Len() == 0)
1789     Выходит из ближайшего цикла или switch — break;
1791   Если (Action.Len() > 0)
1793     Если (IsAddAction(Action))
1795       Вызывает OutResults.Add(DepotFileName, EPerforceState::OpenForAdd)
1797     Иначе
1797       Если (Action == TEXT("edit"))
1799         Вызывает OutResults.Add(DepotFileName, EPerforceState::CheckedOut)
1801       Иначе
1801         Если (IsDeleteAction(Action))
1803           Вызывает OutResults.Add(DepotFileName, EPerforceState::MarkedForDelete)
1805         Иначе
1805           Если (Action == TEXT("branch") || Action == TEXT("integrate"))
1807             Вызывает OutResults.Add(DepotFileName, EPerforceState::Branched)
```

<a id="sym-152628"></a>

## FindWorkspaceFile

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1813 · function

```
const FString & FindWorkspaceFile(const TArray<FPerforceSourceControlState> & InStates,const FString & InDepotFile)
```

Границы Ctags · строки 1813–1824

```
1815 Цикл — for(auto It(InStates.CreateConstIterator()); It; It++)
1817   Если (It->DepotFilename == InDepotFile)
1819     Возвращает It->LocalFilename
1823 Возвращает InDepotFile
```

<a id="sym-152629"></a>

## ParseHistoryResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1826 · function

```
void ParseHistoryResults(FPerforceSourceControlProvider & SCCProvider,const FP4RecordSet & InRecords,const TArray<FPerforceSourceControlState> & InStates,FPerforceFileHistoryMap & OutHistory)
```

AST · строки 1826–1937

```
1828 Если (InRecords.Num() > 0)
1831   Перебор — for (const FP4Record& ClientRecord : InRecords)
1834     Вызывает check(ClientRecord.Contains(TEXT("depotFile")))
1835     Объявляет — const FString& DepotFileName = ClientRecord(TEXT("depotFile"));
1836     Объявляет — const FString& LocalFileName = FindWorkspaceFile(InStates, DepotFileName);
1838     Если (OutHistory.Contains(LocalFileName))
1841       Переходит к следующей итерации — continue;
1844     Объявляет — TArray< TSharedRef<FPerforceSourceControlRevision, ESPMode::ThreadSafe> > Revisions;
1845     Объявляет — int32 RevisionNumbers = 0;
1846     Цикл — for (;;)
1849       Объявляет — FString VarName = FString::Printf(TEXT("rev%d"), RevisionNumbers);
1850       Если (!ClientRecord.Contains(*VarName))
1853         Выходит из ближайшего цикла или switch — break;
1855       Объявляет — const FString& RevisionNumber = ClientRecord(*VarName);
1858       Записывает в VarName значение FString::Printf(TEXT("user%d"), RevisionNumbers)
1859       Вызывает check(ClientRecord.Contains(*VarName))
1860       Объявляет — const FString& UserName = ClientRecord(*VarName);
1863       Записывает в VarName значение FString::Printf(TEXT("time%d"), RevisionNumbers)
1864       Вызывает check(ClientRecord.Contains(*VarName))
1865       Объявляет — const FString& Date = ClientRecord(*VarName);
1868       Записывает в VarName значение FString::Printf(TEXT("change%d"), RevisionNumbers)
1869       Вызывает check(ClientRecord.Contains(*VarName))
1870       Объявляет — const FString& ChangelistNumber = ClientRecord(*VarName);
1873       Записывает в VarName значение FString::Printf(TEXT("desc%d"), RevisionNumbers)
1874       Вызывает check(ClientRecord.Contains(*VarName))
1875       Объявляет — const FString& Description = ClientRecord(*VarName);
1878       Записывает в VarName значение FString::Printf(TEXT("action%d"), RevisionNumbers)
1879       Вызывает check(ClientRecord.Contains(*VarName))
1880       Объявляет — const FString& Action = ClientRecord(*VarName);
1882       Объявляет — FString FileSize(TEXT("0"));
1885       Если (!IsDeleteAction(Action))
1887         Записывает в VarName значение FString::Printf(TEXT("fileSize%d"), RevisionNumbers)
1888         Вызывает check(ClientRecord.Contains(*VarName))
1889         Записывает в FileSize значение ClientRecord(*VarName)
1893       Записывает в VarName значение FString::Printf(TEXT("client%d"), RevisionNumbers)
1894       Вызывает check(ClientRecord.Contains(*VarName))
1895       Объявляет — const FString& ClientSpec = ClientRecord(*VarName);
1898       Объявляет — TSharedPtr<FPerforceSourceControlRevision, ESPMode::ThreadSafe> BranchSource;
1899       Записывает в VarName значение FString::Printf(TEXT("how%d,0"), RevisionNumbers)
1900       Если (ClientRecord.Contains(*VarName))
1902         Записывает в BranchSource значение MakeShareable(new FPerforceSourceControlRevision(SCCProvider))
1904         Записывает в VarName значение FString::Printf(TEXT("file%d,0"), RevisionNumbers)
1905         Объявляет — const FString& BranchSourceFileName = ClientRecord(*VarName);
1906         Записывает в BranchSource->FileName значение FindWorkspaceFile(InStates, BranchSourceFileName)
1908         Записывает в VarName значение FString::Printf(TEXT("erev%d,0"), RevisionNumbers)
1909         Объявляет — const FString& BranchSourceRevision = ClientRecord(*VarName);
1910         Записывает в BranchSource->RevisionNumber значение FCString::Atoi(*BranchSourceRevision)
1913       Объявляет — TSharedRef<FPerforceSourceControlRevision, ESPMode::ThreadSafe> Revision = MakeShareable(new FPerforceSourceControlRevision(SCCProvider));
1914       Записывает в Revision->FileName значение LocalFileName
1915       Записывает в Revision->RevisionNumber значение FCString::Atoi(*RevisionNumber)
1916       Записывает в Revision->Revision значение RevisionNumber
1917       Записывает в Revision->ChangelistNumber значение FCString::Atoi(*ChangelistNumber)
1918       Записывает в Revision->Description значение Description
1919       Записывает в Revision->UserName значение UserName
1920       Записывает в Revision->ClientSpec значение ClientSpec
1921       Записывает в Revision->Action значение Action
1922       Записывает в Revision->BranchSource значение BranchSource
1923       Записывает в Revision->Date значение FDateTime(1970, 1, 1, 0, 0, 0, 0) + FTimespan::FromSeconds(FCString::Atoi(*Date))
1924       Записывает в Revision->FileSize значение FCString::Atoi(*FileSize)
1926       Вызывает Revisions.Add(Revision)
1928       Операция — RevisionNumbers++
1931     Если (Revisions.Num() > 0)
1933       Вызывает OutHistory.Add(LocalFileName, Revisions)
```

<a id="sym-152630"></a>

## GetFileHistory

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1939 · function

```
bool GetFileHistory(FPerforceSourceControlProvider & SCCProvider,FPerforceConnection & Connection,FPerforceSourceControlCommand & InCommand,const TArray<FString> & InFiles,TArray<FPerforceSourceControlState> & OutStates,FPerforceFileHistoryMap & OutHistory)
```

AST · строки 1939–1964

```
1942 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforce::GetFileHistory)
1944 Объявляет — TArray<FString> Parameters;
1945 Объявляет — FP4RecordSet Records;
1947 Вызывает Parameters.Add(TEXT("-s"))
1949 Вызывает Parameters.Add(TEXT("-i"))
1951 Вызывает Parameters.Add(TEXT("-L"))
1953 Вызывает Parameters.Add(TEXT("-t"))
1955 Вызывает Parameters.Add(TEXT("-m 100"))
1956 Вызывает Parameters.Append(InFiles)
1957 Обновляет InCommand.bCommandSuccessful операцией &= с Connection.RunCommand(TEXT("filelog"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
1958 Вызывает ParseHistoryResults(SCCProvider, Records, OutStates, OutHistory)
1959 Вызывает RemoveRedundantErrors(InCommand, TEXT(" - no such file(s)."))
1960 Вызывает RemoveRedundantErrors(InCommand, TEXT(" - file(s) not on client"))
1961 Вызывает RemoveRedundantErrors(InCommand, TEXT("' is not under client's root '"))
1963 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152631"></a>

## ParseDiffResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1966 · function

```
void ParseDiffResults(const FP4RecordSet & InRecords,TArray<FString> & OutModifiedFiles)
```

AST · строки 1966–1978

```
1968 Если (InRecords.Num() > 0)
1971   Перебор — for (const FP4Record& ClientRecord : InRecords)
1973     Объявляет — FString FileName = ClientRecord(TEXT("clientFile"));
1974     Вызывает FPaths::NormalizeFilename(FileName)
1975     Вызывает OutModifiedFiles.Add(FileName)
```

<a id="sym-152632"></a>

## ParseChangelistsResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1980 · function

```
void ParseChangelistsResults(const FP4RecordSet & InRecords,TArray<FPerforceSourceControlChangelistState> & OutStates)
```

AST · строки 1980–1994

```
1983 Перебор — for (const FP4Record& ClientRecord : InRecords)
1985   Объявляет — const FString& ChangelistString = ClientRecord(TEXT("change"));
1986   Объявляет — int32 ChangelistNumber = FCString::Atoi(*ChangelistString);
1988   Объявляет — FPerforceSourceControlChangelist Changelist(ChangelistNumber);
1990   Объявляет — FPerforceSourceControlChangelistState& State = OutStates.Emplace_GetRef(Changelist);
1991   Записывает в State.Description значение ClientRecord(TEXT("desc"))
1992   Записывает в State.bHasShelvedFiles значение ClientRecord.Contains(TEXT("shelved"))
```

<a id="sym-152633"></a>

## FPerforceUpdateStatusWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 1996 · function

```
FName FPerforceUpdateStatusWorker::GetName() const
```

AST · строки 1996–1999

```
1998 Возвращает "UpdateStatus"
```

<a id="sym-152634"></a>

## FPerforceUpdateStatusWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2001 · function

```
bool FPerforceUpdateStatusWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 2001–2181

```
2003 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceUpdateStatusWorker::Execute)
2005 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
2006 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
2008   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
2010   Вызывает check(InCommand.Operation->GetName() == GetName())
2011   Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FUpdateStatus>(InCommand.Operation);
2013   Если (InCommand.Files.Num())
2018     Объявляет — TArray<FString> Parameters;
2021     Вызывает Parameters.Add(TEXT("-Or"))
2024     Объявляет — const TArray<FString>& ContentRoots = InCommand.ContentRoots;
2025     Объявляет — const TArray<FString>& StatusBranches = InCommand.StatusBranchNames;
2028     Перебор — for (FString File : InCommand.Files)
2030       Если (Operation->IsDirectoryPath(File))
2033         Обновляет File операцией /= с TEXT("...")
2035       Иначе
2037         Перебор — for (const FString& Branch : StatusBranches)
2039           Перебор — for (const FString& ContentRoot : ContentRoots)
2042             Объявляет — FString BranchFile;
2043             Если (File.Split(ContentRoot, nullptr, &BranchFile))
2046               Объявляет — FString Ext = FPaths::GetExtension(BranchFile, true);
2047               Если (Ext.Compare(TEXT(".collection"), ESearchCase::IgnoreCase) == 0)
2049                 Переходит к следующей итерации — continue;
2052               Объявляет — TArray<FStringFormatArg> Args = { Branch, ContentRoot, BranchFile };
2053               Вызывает Parameters.Add(FString::Format(TEXT("{0}/{1}{2}"), Args))
2059       Вызывает Parameters.Add(MoveTemp(File))
2063     Записывает в InCommand.bCommandSuccessful значение true
2065     Объявляет — ERunCommandFlags Flags = ERunCommandFlags::Default;
2066     Ветка препроцессора — #if !NO_LOGGING
2069       Если (LogSourceControl.IsSuppressed(ELogVerbosity::Verbose))
2071         Обновляет Flags операцией |= с ERunCommandFlags::DisableCommandLogging
2076     Объявляет — TMap<FString, FBranchModification> BranchModifications;
2077     Если (StatusBranches.Num())
2080       Объявляет — TArray<FString> RevisionParameters = Parameters;
2082       Вызывает RevisionParameters.Insert(TEXT("-Sr"), 0)
2084       Вызывает RevisionParameters.Insert(TEXT("-Of"), 0)
2086       Объявляет — FP4RecordSet RevisionRecords;
2087       Обновляет InCommand.bCommandSuccessful операцией &= с Connection.RunCommand(TEXT("fstat"), RevisionParameters, RevisionRecords, nullptr, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped, Flags)
2088       Вызывает ParseBranchModificationResults(RevisionRecords, InCommand.ResultInfo.ErrorMessages, ContentRoots, BranchModifications)
2091     Объявляет — FP4RecordSet Records;
2092     Обновляет InCommand.bCommandSuccessful операцией &= с Connection.RunCommand(TEXT("fstat"), Parameters, Records, nullptr, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped, Flags)
2093     Вызывает ParseUpdateStatusResults(Records, InCommand.ResultInfo.ErrorMessages, OutStates, ContentRoots, BranchModifications)
2094     Вызывает RemoveRedundantErrors(InCommand, TEXT(" - no such file(s)."), false)
2095     Вызывает RemoveRedundantErrors(InCommand, TEXT("' is not under client's root '"))
2096     Вызывает RemoveRedundantErrors(InCommand, TEXT(" - file(s) not in client view"), false)
2097     Вызывает RemoveRedundantErrors(InCommand, TEXT(" - protected namespace - access denied"), false)
2100     Если (GParseIgnores)
2102       Перебор — for (FPerforceSourceControlState& State : OutStates)
2104         Если (State.State == EPerforceState::NotInDepot)
2106           Объявляет — const bool bIsIgnored = Connection.IsIgnored(State.GetFilename());
2107           Если (bIsIgnored)
2109             Записывает в State.State значение EPerforceState::Ignore
2115   Иначе
2117     Записывает в InCommand.bCommandSuccessful значение true
2120   Если (Operation->ShouldUpdateHistory())
2122     Вызывает GetFileHistory(GetSCCProvider(), Connection, InCommand, InCommand.Files, OutStates, OutHistory)
2125   Если (Operation->ShouldGetOpenedOnly())
2127     Объявляет — const FString ContentFolder = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
2128     Объявляет — const FString FileQuery = FString::Printf(TEXT("%s..."), *ContentFolder);
2129     Объявляет — TArray<FString> Parameters = InCommand.Files;
2130     Вызывает Parameters.Add(FileQuery)
2131     Объявляет — FP4RecordSet Records;
2132     Вызывает Connection.RunCommand(TEXT("opened"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
2133     Обновляет InCommand.bCommandSuccessful операцией &= с (InCommand.ResultInfo.ErrorMessages.Num() == 0)
2134     Вызывает ParseOpenedResults(Records, ANSI_TO_TCHAR(Connection.P4Client.GetClient().Text()), Connection.ClientRoot, OutStateMap)
2135     Вызывает RemoveRedundantErrors(InCommand, TEXT(" - no such file(s)."))
2136     Вызывает RemoveRedundantErrors(InCommand, TEXT("' is not under client's root '"))
2139   Если (Operation->ShouldUpdateModifiedState())
2141     Объявляет — TArray<FString> Parameters;
2142     Объявляет — FP4RecordSet Records;
2145     Если (Operation->ShouldForceUpdate())
2147       Вызывает Parameters.Add(TEXT("-f"))
2150     Вызывает Parameters.Add(TEXT("-sa"))
2151     Перебор — for (FString File : InCommand.Files)
2153       Если (IFileManager::Get().DirectoryExists(*File))
2156         Обновляет File операцией /= с TEXT("...")
2159       Если (Operation->ShouldUpdateModifiedStateToLocalRevision())
2161         Обновляет File операцией += с TEXT("#have")
2164       Вызывает Parameters.Add(MoveTemp(File))
2166     Обновляет InCommand.bCommandSuccessful операцией &= с Connection.RunCommand(TEXT("diff"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
2168     Объявляет — bool bMoveErrorsToInfo = !Operation->ShouldBeQuiet();
2171     Вызывает ParseDiffResults(Records, OutModifiedFiles)
2172     Вызывает RemoveRedundantErrors(InCommand, TEXT(" - no such file(s)."))
2173     Вызывает RemoveRedundantErrors(InCommand, TEXT(" - file(s) not opened for edit"))
2174     Вызывает RemoveRedundantErrors(InCommand, TEXT("' is not under client's root '"))
2175     Вызывает RemoveRedundantErrors(InCommand, TEXT(" - file(s) not opened on this client"))
2176     Вызывает RemoveRedundantErrors(InCommand, TEXT("- file(s) not on client."), bMoveErrorsToInfo)
2180 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152635"></a>

## FPerforceUpdateStatusWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2183 · function

```
bool FPerforceUpdateStatusWorker::UpdateStates() const
```

AST · строки 2183–2232

```
2185 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceUpdateStatusWorker::UpdateStates)
2187 Объявляет — bool bUpdated = false;
2189 Объявляет — const FDateTime Now = FDateTime::Now();
2192 Цикл — for(int StatusIndex = 0; StatusIndex < OutStates.Num(); StatusIndex++)
2194   Объявляет — const FPerforceSourceControlState& Status = OutStates[StatusIndex];
2195   Объявляет — TSharedRef<FPerforceSourceControlState, ESPMode::ThreadSafe> State = GetSCCProvider().GetStateInternal(Status.LocalFilename);
2198   Объявляет — auto History = MoveTemp(State->History);
2199   Записывает в *State значение Status
2200   Записывает в State->History значение MoveTemp(History)
2201   Записывает в State->TimeStamp значение Now
2202   Записывает в bUpdated значение true
2203   Вызывает PerforceWorkersTedsUtility::UpdateEditorDataStorage(*State)
2207 Обновляет bUpdated операцией |= с UpdateCachedStates(GetSCCProvider(), OutStateMap)
2210 Цикл — for(FPerforceFileHistoryMap::TConstIterator It(OutHistory); It; ++It)
2212   Объявляет — TSharedRef<FPerforceSourceControlState, ESPMode::ThreadSafe> State = GetSCCProvider().GetStateInternal(It.Key());
2213   Объявляет — const TArray< TSharedRef<FPerforceSourceControlRevision, ESPMode::ThreadSafe> >& History = It.Value();
2214   Записывает в State->History значение History
2215   Записывает в State->TimeStamp значение Now
2216   Записывает в bUpdated значение true
2217   Вызывает PerforceWorkersTedsUtility::UpdateEditorDataStorage(*State)
2221 Цикл — for(int ModifiedIndex = 0; ModifiedIndex < OutModifiedFiles.Num(); ModifiedIndex++)
2223   Объявляет — const FString& FileName = OutModifiedFiles[ModifiedIndex];
2224   Объявляет — TSharedRef<FPerforceSourceControlState, ESPMode::ThreadSafe> State = GetSCCProvider().GetStateInternal(FileName);
2225   Записывает в State->bModifed значение true
2226   Записывает в State->TimeStamp значение Now
2227   Записывает в bUpdated значение true
2228   Вызывает PerforceWorkersTedsUtility::UpdateEditorDataStorage(*State)
2231 Возвращает !bForceQuiet && bUpdated
```

<a id="sym-152636"></a>

## FPerforceGetWorkspacesWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2234 · function

```
FName FPerforceGetWorkspacesWorker::GetName() const
```

AST · строки 2234–2237

```
2236 Возвращает "GetWorkspaces"
```

<a id="sym-152637"></a>

## FPerforceGetWorkspacesWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2239 · function

```
bool FPerforceGetWorkspacesWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 2239–2255

```
2241 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceGetWorkspacesWorker::Execute)
2243 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
2244 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
2246   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
2247   Объявляет — TArray<FScWorkspaceInfo> OutWorkspaces;
2248   Записывает в InCommand.bCommandSuccessful значение Connection.GetWorkspaces(InCommand.ConnectionInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), OutWorkspaces, InCommand.ResultInfo)
2250   Вызывает check(InCommand.Operation->GetName() == GetName())
2251   Объявляет — TSharedRef<FGetWorkspaces, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FGetWorkspaces>(InCommand.Operation);
2252   Записывает в Operation->Results значение MoveTemp(OutWorkspaces)
2254 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152638"></a>

## FPerforceGetWorkspacesWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2257 · function

```
bool FPerforceGetWorkspacesWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2257–2260

```
2259 Возвращает false
```

<a id="sym-152639"></a>

## FPerforceGetProjectWorkspacesWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2262 · function

```
FName FPerforceGetProjectWorkspacesWorker::GetName() const
```

AST · строки 2262–2265

```
2264 Возвращает "GetProjectWorkspaces"
```

<a id="sym-152640"></a>

## FPerforceGetProjectWorkspacesWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2267 · function

```
bool FPerforceGetProjectWorkspacesWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 2267–2283

```
2269 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceGetProjectWorkspacesWorker::Execute)
2271 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
2272 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
2274   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
2275   Объявляет — TArray<FString> ClientSpecList;
2276   Записывает в InCommand.bCommandSuccessful значение Connection.GetProjectWorkspaces(InCommand.ConnectionInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), ClientSpecList, InCommand.ResultInfo)
2278   Вызывает check(InCommand.Operation->GetName() == GetName())
2279   Объявляет — TSharedRef<FGetProjectWorkspaces, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FGetProjectWorkspaces>(InCommand.Operation);
2280   Записывает в Operation->Results значение ClientSpecList
2282 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152641"></a>

## FPerforceGetProjectWorkspacesWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2285 · function

```
bool FPerforceGetProjectWorkspacesWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2285–2288

```
2287 Возвращает false
```

<a id="sym-152642"></a>

## FPerforceGetPendingChangelistsWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2290 · function

```
FName FPerforceGetPendingChangelistsWorker::GetName() const
```

AST · строки 2290–2293

```
2292 Возвращает "GetPendingChangelists"
```

<a id="sym-152643"></a>

## GetOpenedFilesInChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2295 · function

```
bool GetOpenedFilesInChangelist(FPerforceConnection & Connection,FPerforceSourceControlCommand & InCommand,TOptional<FPerforceSourceControlChangelist> Changelist,TArray<FPerforceSourceControlState> & FilesStates)
```

AST · строки 2295–2327

```
2301 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforce::GetOpenedFilesInChangelist)
2303 Объявляет — TArray<FString> Parameters;
2304 Если (Changelist.IsSet())
2306   Вызывает Parameters.Add(TEXT("-c"))
2307   Вызывает Parameters.Add(Changelist.GetValue().ToString())
2309 Иначе
2311   Вызывает Parameters.Add(TEXT("-u"))
2312   Вызывает Parameters.Add(InCommand.ConnectionInfo.UserName)
2313   Вызывает Parameters.Add(TEXT("-C"))
2314   Вызывает Parameters.Add(InCommand.ConnectionInfo.Workspace)
2317 Объявляет — FP4RecordSet Records;
2318 Вызывает Connection.RunCommand(TEXT("opened"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
2319 Обновляет InCommand.bCommandSuccessful операцией &= с (InCommand.ResultInfo.ErrorMessages.Num() == 0)
2321 Если (InCommand.bCommandSuccessful)
2323   Вызывает ParseOpenedResults(Records, ANSI_TO_TCHAR(Connection.P4Client.GetClient().Text()), Connection.ClientRoot, FilesStates)
2326 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152644"></a>

## ParseWhereResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2329 · function

```
void ParseWhereResults(FP4RecordSet & InRecords,TMap<FString,FString> & DepotToFileMap)
```

AST · строки 2329–2341

```
2331 Перебор — for (const FP4Record& Record : InRecords)
2333   Объявляет — const FString& DepotFile = Record(TEXT("depotFile"));
2334   Объявляет — FString ClientFile = Record(TEXT("path")).Replace(TEXT("\\"), TEXT("/"));
2336   Если (DepotFile.Len() > 0 && ClientFile.Len() > 0)
2338     Вызывает DepotToFileMap.Emplace(DepotFile, ClientFile)
```

<a id="sym-152645"></a>

## GetDepotFileToLocalFileMap

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2343 · function

```
bool GetDepotFileToLocalFileMap(FPerforceConnection & Connection,FPerforceSourceControlCommand & InCommand,const TMap<FString,EPerforceState::Type> & InDepotFiles,TMap<FString,FString> & OutDepotToLocalMap)
```

AST · строки 2343–2370

```
2345 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforce::GetDepotFileToLocalFileMap)
2347 Если (InDepotFiles.Num() == 0)
2349   Возвращает true
2352 Объявляет — TArray<FString> Parameters;
2353 Цикл — for (TMap<FString, EPerforceState::Type>::TConstIterator It(InDepotFiles); It; ++It)
2355   Вызывает Parameters.Add(It.Key())
2358 Объявляет — FP4RecordSet Records;
2359 Вызывает Connection.RunCommand(TEXT("where"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
2361 Если (!InCommand.ResultInfo.HasErrors())
2363   Вызывает ParseWhereResults(Records, OutDepotToLocalMap)
2364   Возвращает true
2366 Иначе
2368   Возвращает false
```

<a id="sym-152646"></a>

## FPerforceGetPendingChangelistsWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2372 · function

```
bool FPerforceGetPendingChangelistsWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 2372–2523

```
2374 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceGetPendingChangelistsWorker::Execute)
2376 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
2378 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
2380   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
2382   Объявляет — TSharedRef<FUpdatePendingChangelistsStatus, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FUpdatePendingChangelistsStatus>(InCommand.Operation);
2384   Записывает в InCommand.bCommandSuccessful значение true
2386   Если (Operation->ShouldUpdateAllChangelists())
2389     Объявляет — FPerforceSourceControlChangelistState& State = OutChangelistsStates.Emplace_GetRef(FPerforceSourceControlChangelist::DefaultChangelist);
2395   Объявляет — TArray<FString> Parameters;
2396   Вызывает Parameters.Add(TEXT("-l"))
2397   Вызывает Parameters.Add(TEXT("-spending"))
2398   Вызывает Parameters.Add(TEXT("-u"))
2399   Вызывает Parameters.Add(InCommand.ConnectionInfo.UserName)
2400   Вызывает Parameters.Add(TEXT("-c"))
2401   Вызывает Parameters.Add(InCommand.ConnectionInfo.Workspace)
2403   Объявляет — FP4RecordSet Records;
2404   Вызывает Connection.RunCommand(TEXT("changes"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
2405   Обновляет InCommand.bCommandSuccessful операцией &= с (InCommand.ResultInfo.ErrorMessages.Num() == 0)
2407   Вызывает ParseChangelistsResults(Records, OutChangelistsStates)
2410   Если (!Operation->ShouldUpdateAllChangelists())
2412     Объявляет — const TArray<FSourceControlChangelistRef>& RequestedChangelists = Operation->GetChangelistsToUpdate();
2413     Вызывает OutChangelistsStates.RemoveAll([&RequestedChangelists](const FPerforceSourceControlChangelistState& ChangelistState) { FPerforceSourceControlChangelistRef RemoveChangelistCandidate = StaticCastSharedRef<FPerforceSourceControlChangelist>(ChangelistState.GetChangelist()); return !RequestedChangelists.ContainsByPredicate([&RemoveChangelistCandidate](const FSourceControlChangelistRef& Requested) { return StaticCastSharedRef<FPerforceSourceControlChangelist>(Requested)->ToInt() == RemoveChangelistCandidate->ToInt(); }); })
2424   Записывает в bCleanupCache значение InCommand.bCommandSuccessful
2427   Объявляет — auto ShouldContinueProcessing = [&InCommand]() { return InCommand.bCommandSuccessful && !InCommand.IsCanceled(); };
2429   Если (Operation->ShouldUpdateFilesStates())
2431     Вызывает OutCLFilesStates.Reserve(OutChangelistsStates.Num())
2432     Объявляет — TArray<FPerforceSourceControlState> AllFilesStates;
2433     Вызывает GetOpenedFilesInChangelist(Connection, InCommand, {}, AllFilesStates)
2435     Если (ShouldContinueProcessing() && AllFilesStates.Num() && OutChangelistsStates.Num())
2437       Вызывает Algo::SortBy(AllFilesStates, [](const FPerforceSourceControlState& State){ return State.Changelist.ToInt(); })
2438       Вызывает Algo::SortBy(OutChangelistsStates, [](const FPerforceSourceControlChangelistState& State){ return StaticCastSharedRef<FPerforceSourceControlChangelist>(State.GetChangelist())->ToInt();})
2442       Вызывает OutCLFilesStates.AddDefaulted(OutChangelistsStates.Num())
2443       Цикл — for (int32 ChangelistIndex = 0, FileIndex = 0; FileIndex < AllFilesStates.Num() && ChangelistIndex < OutChangelistsStates.Num(); ++ChangelistIndex)
2445         Объявляет — const int32 ChangelistChangelist = StaticCastSharedRef<FPerforceSourceControlChangelist>(OutChangelistsStates[ChangelistIndex].GetChangelist())->ToInt();
2446         Цикл — for (; FileIndex < AllFilesStates.Num(); ++FileIndex)
2448           Объявляет — int32 FileChangelist = AllFilesStates[FileIndex].Changelist.ToInt();
2449           Если (FileChangelist == ChangelistChangelist)
2451             Вызывает OutCLFilesStates[ChangelistIndex].Add(MoveTemp(AllFilesStates[FileIndex]))
2453           Иначе
2453             Если (FileChangelist < ChangelistChangelist)
2456               Переходит к следующей итерации — continue;
2458             Иначе
2460               Выходит из ближайшего цикла или switch — break;
2467   Если (Operation->ShouldUpdateShelvedFilesStates())
2469     Вызывает OutCLShelvedFilesStates.Reserve(OutChangelistsStates.Num())
2471     Перебор — for (FPerforceSourceControlChangelistState& ChangelistState : OutChangelistsStates)
2473       Если (!ShouldContinueProcessing())
2475         Выходит из ближайшего цикла или switch — break;
2478       Если (!ChangelistState.bHasShelvedFiles)
2480         Вызывает OutCLShelvedFilesStates.Emplace()
2481         Вызывает OutCLShelvedFilesMap.Emplace()
2482         Переходит к следующей итерации — continue;
2485       Объявляет — TArray<FString> Parameters;
2486       Вызывает Parameters.Add(TEXT("-s"))
2487       Вызывает Parameters.Add(TEXT("-S"))
2488       Вызывает Parameters.Add(ChangelistState.Changelist.ToString())
2490       Объявляет — FP4RecordSet Records;
2491       Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("describe"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
2493       Если (InCommand.bCommandSuccessful)
2495         Объявляет — TMap<FString, EPerforceState::Type>& OutShelvedStateMap = OutCLShelvedFilesStates.Emplace_GetRef();
2496         Вызывает ParseShelvedChangelistResults(Records, OutShelvedStateMap)
2498         Объявляет — TMap<FString, FString>& OutShelvedFileMap = OutCLShelvedFilesMap.Emplace_GetRef();
2499         Вызывает GetDepotFileToLocalFileMap(Connection, InCommand, OutShelvedStateMap, OutShelvedFileMap)
2508         Объявляет — const bool bMoveToInfo = false;
2509         Вызывает RemoveRedundantErrors(InCommand, TEXT(" - file(s) not in client view."), bMoveToInfo)
2515 Если (InCommand.IsCanceled() || !InCommand.bCommandSuccessful)
2517   Вызывает OutChangelistsStates.Empty()
2518   Вызывает OutCLFilesStates.Empty()
2519   Вызывает OutCLShelvedFilesStates.Empty()
2522 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152647"></a>

## FPerforceGetPendingChangelistsWorker::Execute::__anon472909000402

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2414 · function

```
FPerforceGetPendingChangelistsWorker::Execute::__anon472909000402(const FPerforceSourceControlChangelistState& ChangelistState)
```

Лямбда AST · строки 2414–2420

```
2413 Захват лямбды — [&RequestedChangelists]
2415 Объявляет — FPerforceSourceControlChangelistRef RemoveChangelistCandidate = StaticCastSharedRef<FPerforceSourceControlChangelist>(ChangelistState.GetChangelist());
2416 Возвращает !RequestedChangelists.ContainsByPredicate([&RemoveChangelistCandidate](const FSourceControlChangelistRef& Requested) { return StaticCastSharedRef<FPerforceSourceControlChangelist>(Requested)->ToInt() == RemoveChangelistCandidate->ToInt(); })
```

<a id="sym-152648"></a>

## FPerforceGetPendingChangelistsWorker::Execute::__anon472909000402::__anon472909000502

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2417 · function

```
FPerforceGetPendingChangelistsWorker::Execute::__anon472909000402::__anon472909000502(const FSourceControlChangelistRef& Requested)
```

Лямбда AST · строки 2417–2419

```
2416 Захват лямбды — [&RemoveChangelistCandidate]
2418 Возвращает StaticCastSharedRef<FPerforceSourceControlChangelist>(Requested)->ToInt() == RemoveChangelistCandidate->ToInt()
```

<a id="sym-152649"></a>

## FPerforceGetPendingChangelistsWorker::Execute::__anon472909000602

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2427 · function

```
FPerforceGetPendingChangelistsWorker::Execute::__anon472909000602()
```

Лямбда AST · строки 2427–2427

```
2427 Захват лямбды — [&InCommand]
2427 Возвращает InCommand.bCommandSuccessful && !InCommand.IsCanceled()
```

<a id="sym-152650"></a>

## FPerforceGetPendingChangelistsWorker::Execute::__anon472909000702

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2437 · function

```
FPerforceGetPendingChangelistsWorker::Execute::__anon472909000702(const FPerforceSourceControlState& State)
```

Лямбда AST · строки 2437–2437

```
2437 Захват лямбды — []
2437 Возвращает State.Changelist.ToInt()
```

<a id="sym-152651"></a>

## FPerforceGetPendingChangelistsWorker::Execute::__anon472909000802

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2438 · function

```
FPerforceGetPendingChangelistsWorker::Execute::__anon472909000802(const FPerforceSourceControlChangelistState& State)
```

Лямбда AST · строки 2438–2439

```
2438 Захват лямбды — []
2439 Возвращает StaticCastSharedRef<FPerforceSourceControlChangelist>(State.GetChangelist())->ToInt()
```

<a id="sym-152652"></a>

## AddShelvedFilesToChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2525 · function

```
bool AddShelvedFilesToChangelist(FPerforceSourceControlProvider & SCCProvider,const TMap<FString,EPerforceState::Type> & FilesToAdd,const TMap<FString,FString> & DepotToFileMap,TSharedRef<FPerforceSourceControlChangelistState,ESPMode::ThreadSafe> & ChangelistState,const FDateTime * TimeStamp=nullptr)
```

AST · строки 2525–2573

```
2529 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforce::AddShelvedFilesToChangelist)
2531 Объявляет — const FDateTime Now = (TimeStamp ? *TimeStamp : FDateTime::Now());
2533 Цикл — for (TMap<FString, EPerforceState::Type>::TConstIterator It(FilesToAdd); It; ++It)
2535   Объявляет — FString ItDepotFilename = It.Key();
2536   Объявляет — FString ItFilename = ItDepotFilename;
2538   Если (DepotToFileMap.Contains(ItDepotFilename))
2540     Записывает в ItFilename значение DepotToFileMap[It.Key()]
2543   Объявляет — FSourceControlStateRef* SourceControlStateRef = ChangelistState->ShelvedFiles.Find(ItFilename);
2545   Если (!SourceControlStateRef)
2548     Объявляет — TSharedRef<FPerforceSourceControlState, ESPMode::ThreadSafe> ShelvedFileState = MakeShareable(new FPerforceSourceControlState(ItFilename));
2549     Записывает в ShelvedFileState->DepotFilename значение ItDepotFilename
2552     Если (It.Value() != EPerforceState::MarkedForDelete)
2554       Объявляет — TSharedRef<FPerforceSourceControlRevision, ESPMode::ThreadSafe> ShelvedRevision = MakeShareable(new FPerforceSourceControlRevision(SCCProvider));
2555       Записывает в ShelvedRevision->FileName значение ShelvedFileState->DepotFilename
2556       Записывает в ShelvedRevision->ChangelistNumber значение StaticCastSharedRef<FPerforceSourceControlChangelist>(ChangelistState->GetChangelist())->ToInt()
2557       Записывает в ShelvedRevision->bIsShelve значение true
2559       Вызывает ShelvedFileState->History.Add(ShelvedRevision)
2563     Записывает в SourceControlStateRef значение &ChangelistState->ShelvedFiles.Add(ItFilename, ShelvedFileState)
2566   Объявляет — TSharedRef<FPerforceSourceControlState, ESPMode::ThreadSafe> FileState = StaticCastSharedRef<FPerforceSourceControlState>(*SourceControlStateRef);
2568   Вызывает FileState->SetState(It.Value())
2569   Записывает в FileState->TimeStamp значение Now
2572 Возвращает FilesToAdd.Num() > 0
```

<a id="sym-152653"></a>

## AddShelvedFilesToChangelist

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2575 · function

```
bool AddShelvedFilesToChangelist(FPerforceSourceControlProvider & SCCProvider,const TMap<FString,EPerforceState::Type> & FilesToAdd,const TMap<FString,FString> & DepotToFileMap,const FPerforceSourceControlChangelist & Changelist)
```

AST · строки 2575–2580

```
2578 Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = SCCProvider.GetStateInternal(Changelist);
2579 Возвращает AddShelvedFilesToChangelist(SCCProvider, FilesToAdd, DepotToFileMap, ChangelistState)
```

<a id="sym-152654"></a>

## FPerforceGetPendingChangelistsWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2582 · function

```
bool FPerforceGetPendingChangelistsWorker::UpdateStates() const
```

AST · строки 2582–2646

```
2584 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceGetPendingChangelistsWorker::UpdateStates)
2586 Объявляет — bool bUpdated = false;
2588 Объявляет — const FDateTime Now = FDateTime::Now();
2591 Цикл — for (int StatusIndex = 0; StatusIndex < OutChangelistsStates.Num(); StatusIndex++)
2593   Объявляет — const FPerforceSourceControlChangelistState& CLStatus = OutChangelistsStates[StatusIndex];
2594   Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = GetSCCProvider().GetStateInternal(CLStatus.Changelist);
2596   Записывает в *ChangelistState значение CLStatus
2597   Записывает в ChangelistState->TimeStamp значение Now
2598   Записывает в bUpdated значение true
2601   Объявляет — bool bUpdateFilesStates = (OutCLFilesStates.Num() == OutChangelistsStates.Num());
2602   Если (bUpdateFilesStates)
2604     Вызывает ChangelistState->Files.Reset(OutCLFilesStates[StatusIndex].Num())
2605     Перебор — for (const auto& FileState : OutCLFilesStates[StatusIndex])
2607       Объявляет — TSharedRef<FPerforceSourceControlState, ESPMode::ThreadSafe> CachedFileState = GetSCCProvider().GetStateInternal(FileState.LocalFilename);
2608       Вызывает CachedFileState->Update(FileState, &Now)
2609       Вызывает ChangelistState->Files.AddUnique(CachedFileState)
2614   Объявляет — bool bUpdateShelvedFiles = (OutCLShelvedFilesStates.Num() == OutChangelistsStates.Num());
2615   Если (bUpdateShelvedFiles)
2617     Вызывает ChangelistState->ShelvedFiles.Reset()
2618     Вызывает ChangelistState->ShelvedFiles.Reserve(OutCLShelvedFilesStates[StatusIndex].Num())
2619     Вызывает AddShelvedFilesToChangelist(GetSCCProvider(), OutCLShelvedFilesStates[StatusIndex], OutCLShelvedFilesMap[StatusIndex], ChangelistState, &Now)
2623 Если (bCleanupCache)
2625   Объявляет — TArray<FPerforceSourceControlChangelist> ChangelistsToRemove;
2626   Вызывает GetSCCProvider().GetCachedStateByPredicate([this, &ChangelistsToRemove](const FSourceControlChangelistStateRef& InCLState) { TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> CLState = StaticCastSharedRef<FPerforceSourceControlChangelistState>(InCLState); if (Algo::NoneOf(OutChangelistsStates, [&CLState](const FPerforceSourceControlChangelistState& UpdatedCLState) { return CLState->Changelist == UpdatedCLState.Changelist; })) { ChangelistsToRemove.Add(CLState->Changelist); } return false; })
2639   Перебор — for (const FPerforceSourceControlChangelist& ChangelistToRemove : ChangelistsToRemove)
2641     Вызывает GetSCCProvider().RemoveChangelistFromCache(ChangelistToRemove)
2645 Возвращает bUpdated
```

<a id="sym-152655"></a>

## FPerforceGetPendingChangelistsWorker::UpdateStates::__anon472909000902

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2626 · function

```
FPerforceGetPendingChangelistsWorker::UpdateStates::__anon472909000902(const FSourceControlChangelistStateRef& InCLState)
```

Лямбда AST · строки 2626–2637

```
2626 Захват лямбды — [this, &ChangelistsToRemove]
2627 Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> CLState = StaticCastSharedRef<FPerforceSourceControlChangelistState>(InCLState);
2629 Если (Algo::NoneOf(OutChangelistsStates, [&CLState](const FPerforceSourceControlChangelistState& UpdatedCLState) { return CLState->Changelist == UpdatedCLState.Changelist; }))
2633   Вызывает ChangelistsToRemove.Add(CLState->Changelist)
2636 Возвращает false
```

<a id="sym-152656"></a>

## FPerforceGetPendingChangelistsWorker::UpdateStates::__anon472909000902::__anon472909000a02

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2629 · function

```
FPerforceGetPendingChangelistsWorker::UpdateStates::__anon472909000902::__anon472909000a02(const FPerforceSourceControlChangelistState& UpdatedCLState)
```

Лямбда AST · строки 2629–2631

```
2629 Захват лямбды — [&CLState]
2630 Возвращает CLState->Changelist == UpdatedCLState.Changelist
```

<a id="sym-152657"></a>

## FPerforceCopyWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2649 · function

```
FName FPerforceCopyWorker::GetName() const
```

AST · строки 2649–2652

```
2651 Возвращает "Copy"
```

<a id="sym-152658"></a>

## FPerforceCopyWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2654 · function

```
bool FPerforceCopyWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 2654–2710

```
2656 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceCopyWorker::Execute)
2658 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
2659 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
2661   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
2663   Вызывает check(InCommand.Operation->GetName() == GetName())
2664   Объявляет — TSharedRef<FCopy, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FCopy>(InCommand.Operation);
2666   Объявляет — FString DestinationPath = FPaths::ConvertRelativePathToFull(Operation->GetDestination());
2668   Объявляет — TArray<FString> Parameters;
2670   Вызывает AppendChangelistParameter(GetSCCProvider(), Parameters)
2672   Объявляет — FP4RecordSet Records;
2673   Если (Operation->CopyMethod == FCopy::ECopyMethod::Branch || GAlwaysBranchFilesOnCopy)
2675     Вызывает Parameters.Append(InCommand.Files)
2676     Вызывает Parameters.Add(DestinationPath)
2678     Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("integrate"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
2684     Если (InCommand.bCommandSuccessful)
2686       Объявляет — TArray<FString> ResolveParameters;
2687       Выбор ветви — switch (Operation->ResolveMethod)
2689         Ветка FCopy::EResolveMethod::AcceptTarget
2690           Вызывает ResolveParameters.Add(TEXT("-ay"))
2691           Выходит из ближайшего цикла или switch — break;
2692         Ветка FCopy::EResolveMethod::AcceptSource
2693           Вызывает ResolveParameters.Add(TEXT("-at"))
2694           Выходит из ближайшего цикла или switch — break;
2696       Вызывает ResolveParameters.Add(MoveTemp(DestinationPath))
2697       Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("resolve"), ResolveParameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
2700   Иначе
2702     Вызывает Parameters.Add(MoveTemp(DestinationPath))
2704     Вызывает check(Operation->CopyMethod == FCopy::ECopyMethod::Add)
2706     Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("add"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
2709 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152659"></a>

## FPerforceCopyWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2712 · function

```
bool FPerforceCopyWorker::UpdateStates() const
```

AST · строки 2712–2716

```
2714 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceCopyWorker::UpdateStates)
2715 Возвращает UpdateCachedStates(GetSCCProvider(), OutResults)
```

<a id="sym-152660"></a>

## FPerforceResolveWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2719 · function

```
FName FPerforceResolveWorker::GetName() const
```

AST · строки 2719–2722

```
2721 Возвращает "Resolve"
```

<a id="sym-152661"></a>

## FPerforceResolveWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2724 · function

```
bool FPerforceResolveWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 2724–2748

```
2726 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceResolveWorker::Execute)
2728 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
2729 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
2731   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
2733   Объявляет — TArray<FString> Parameters;
2735   Вызывает Parameters.Add("-ay")
2736   Вызывает Parameters.Append(InCommand.Files)
2737   Вызывает AppendChangelistParameter(GetSCCProvider(), Parameters)
2739   Объявляет — FP4RecordSet Records;
2740   Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("resolve"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
2741   Если ( InCommand.bCommandSuccessful )
2743     Записывает в UpdatedFiles значение InCommand.Files
2747 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152662"></a>

## FPerforceResolveWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2750 · function

```
bool FPerforceResolveWorker::UpdateStates() const
```

AST · строки 2750–2762

```
2752 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceResolveWorker::UpdateStates)
2754 Перебор — for( const auto& Filename : UpdatedFiles )
2756   Объявляет — auto State = GetSCCProvider().GetStateInternal( Filename );
2757   Записывает в State->LocalRevNumber значение State->DepotRevNumber
2758   Записывает в State->PendingResolveInfo значение {}
2761 Возвращает UpdatedFiles.Num() > 0
```

<a id="sym-152663"></a>

## FPerforceChangeStatusWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2764 · function

```
FName FPerforceChangeStatusWorker::GetName() const
```

AST · строки 2764–2767

```
2766 Возвращает "ChangeStatus"
```

<a id="sym-152664"></a>

## FPerforceChangeStatusWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2769 · function

```
bool FPerforceChangeStatusWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 2769–2807

```
2771 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceChangeStatusWorker::Execute)
2773 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
2774 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
2776   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
2778   Объявляет — TArray<FString> Parameters;
2779   Вызывает Parameters.Append(InCommand.Files)
2781   Объявляет — FP4RecordSet Records;
2782   Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("cstat"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
2783   Если (InCommand.bCommandSuccessful)
2785     Объявляет — TSharedRef<FPerforceSourceControlChangeStatusOperation, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FPerforceSourceControlChangeStatusOperation>(InCommand.Operation);
2787     Перебор — for (const FP4Record& Record : Records)
2789       Объявляет — const FString Changelist = Record[TEXT("change")];
2790       Объявляет — const FString StatusText = Record[TEXT("status")];
2791       Объявляет — EChangelistStatus Status = EChangelistStatus::Have;
2792       Если (StatusText == TEXT("need"))
2794         Записывает в Status значение EChangelistStatus::Need
2796       Иначе
2796         Если (StatusText == TEXT("partial"))
2798           Записывает в Status значение EChangelistStatus::Partial
2801       Вызывает Operation->OutResults.Add({ Changelist, Status })
2806 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152665"></a>

## FPerforceChangeStatusWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2809 · function

```
bool FPerforceChangeStatusWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2809–2812

```
2811 Возвращает true
```

<a id="sym-152666"></a>

## FPerforceNewChangelistWorker::FPerforceNewChangelistWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2814 · function

```
FPerforceNewChangelistWorker::FPerforceNewChangelistWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 2814–2819

```
2815 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider) , NewChangelistState(NewChangelist)
2817 Пустое тело функции.
```

<a id="sym-152667"></a>

## FPerforceNewChangelistWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2821 · function

```
FName FPerforceNewChangelistWorker::GetName() const
```

AST · строки 2821–2824

```
2823 Возвращает "NewChangelist"
```

<a id="sym-152668"></a>

## FPerforceNewChangelistWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2826 · function

```
bool FPerforceNewChangelistWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 2826–2872

```
2828 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceNewChangelistWorker::Execute)
2830 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
2832 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
2834   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
2836   Вызывает check(InCommand.Operation->GetName() == GetName())
2837   Объявляет — TSharedRef<FNewChangelist, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FNewChangelist>(InCommand.Operation);
2839   Объявляет — int32 ChangeList = Connection.CreatePendingChangelist(Operation->GetDescription(), TArray<FString>(), FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.ResultInfo);
2841   Записывает в InCommand.bCommandSuccessful значение (ChangeList > 0)
2844   Если (ChangeList > 0)
2846     Записывает в NewChangelist значение FPerforceSourceControlChangelist(ChangeList)
2847     Записывает в NewChangelistState.Changelist значение NewChangelist
2848     Записывает в NewChangelistState.Description значение Operation->GetDescription().ToString()
2849     Записывает в NewChangelistState.bHasShelvedFiles значение false
2851     Вызывает Operation->SetNewChangelist(MakeShared<FPerforceSourceControlChangelist>(NewChangelist))
2853     Если (InCommand.Files.Num() > 0)
2856       Если (!RunReopenCommand(InCommand, InCommand.Files, NewChangelist, &MovedFiles))
2859         Объявляет — FP4RecordSet Records;
2860         Объявляет — TArray<FString> ChangeParams;
2861         Вызывает ChangeParams.Add(TEXT("-d"))
2862         Вызывает ChangeParams.Add(NewChangelist.ToString())
2863         Вызывает Connection.RunCommand(TEXT("change"), ChangeParams, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
2865         Записывает в InCommand.bCommandSuccessful значение false
2871 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152669"></a>

## FPerforceNewChangelistWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2874 · function

```
bool FPerforceNewChangelistWorker::UpdateStates() const
```

AST · строки 2874–2908

```
2876 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceNewChangelistWorker::UpdateStates)
2878 Если (NewChangelist.IsInitialized())
2880   Объявляет — const FDateTime Now = FDateTime::Now();
2882   Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = GetSCCProvider().GetStateInternal(NewChangelist);
2883   Записывает в *ChangelistState значение NewChangelistState
2884   Записывает в ChangelistState->TimeStamp значение Now
2886   Перебор — for (const FString& MovedFile : MovedFiles)
2888     Объявляет — TSharedRef<FPerforceSourceControlState, ESPMode::ThreadSafe> FileState = GetSCCProvider().GetStateInternal(MovedFile);
2891     Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> PreviousChangelist = GetSCCProvider().GetStateInternal(FileState->Changelist);
2892     Вызывает PreviousChangelist->Files.Remove(FileState)
2895     Вызывает ChangelistState->Files.Add(FileState)
2898     Записывает в FileState->Changelist значение NewChangelist
2899     Записывает в FileState->TimeStamp значение Now
2902   Возвращает true
2904 Иначе
2906   Возвращает false
```

<a id="sym-152670"></a>

## FPerforceDeleteChangelistWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2911 · function

```
FName FPerforceDeleteChangelistWorker::GetName() const
```

AST · строки 2911–2914

```
2913 Возвращает "DeleteChangelist"
```

<a id="sym-152671"></a>

## FPerforceDeleteChangelistWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2916 · function

```
bool FPerforceDeleteChangelistWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 2916–2950

```
2918 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceDeleteChangelistWorker::Execute)
2920 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
2923 Если (InCommand.Changelist.IsDefault())
2925   Записывает в InCommand.bCommandSuccessful значение false
2927 Иначе
2927   Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
2929     Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
2930     Вызывает check(InCommand.Operation->GetName() == GetName())
2931     Объявляет — TSharedRef<FDeleteChangelist, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FDeleteChangelist>(InCommand.Operation);
2933     Объявляет — FP4RecordSet Records;
2934     Объявляет — TArray<FString> Params;
2935     Вызывает Params.Add(TEXT("-d"))
2936     Вызывает Params.Add(InCommand.Changelist.ToString())
2938     Вызывает Connection.RunCommand(TEXT("change"), Params, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
2940     Записывает в InCommand.bCommandSuccessful значение (InCommand.ResultInfo.ErrorMessages.Num() == 0)
2943     Если (InCommand.bCommandSuccessful)
2945       Записывает в DeletedChangelist значение InCommand.Changelist
2949 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152672"></a>

## FPerforceDeleteChangelistWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2952 · function

```
bool FPerforceDeleteChangelistWorker::UpdateStates() const
```

AST · строки 2952–2964

```
2954 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceDeleteChangelistWorker::UpdateStates)
2956 Если (!DeletedChangelist.IsDefault())
2958   Возвращает GetSCCProvider().RemoveChangelistFromCache(DeletedChangelist)
2960 Иначе
2962   Возвращает false
```

<a id="sym-152673"></a>

## FPerforceEditChangelistWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2967 · function

```
FName FPerforceEditChangelistWorker::GetName() const
```

AST · строки 2967–2970

```
2969 Возвращает "EditChangelist"
```

<a id="sym-152674"></a>

## FPerforceEditChangelistWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 2972 · function

```
bool FPerforceEditChangelistWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 2972–3004

```
2974 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceEditChangelistWorker::Execute)
2976 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
2977 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
2979   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
2980   Вызывает check(InCommand.Operation->GetName() == GetName())
2981   Объявляет — TSharedRef<FEditChangelist, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FEditChangelist>(InCommand.Operation);
2983   Объявляет — int32 ChangelistNumber = -1;
2985   Если (InCommand.Changelist.IsDefault())
2987     Записывает в ChangelistNumber значение Connection.CreatePendingChangelist(Operation->GetDescription(), InCommand.Files, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.ResultInfo)
2989   Иначе
2991     Записывает в ChangelistNumber значение Connection.EditPendingChangelist(Operation->GetDescription(), InCommand.Changelist.ToInt(), FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.ResultInfo)
2994   Записывает в InCommand.bCommandSuccessful значение (ChangelistNumber == InCommand.Changelist.ToInt() || (ChangelistNumber >= 0 && InCommand.Changelist.IsDefault()))
2996   Если (InCommand.bCommandSuccessful)
2998     Записывает в EditedChangelist значение FPerforceSourceControlChangelist(ChangelistNumber)
2999     Записывает в EditedDescription значение Operation->GetDescription()
3003 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152675"></a>

## FPerforceEditChangelistWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3006 · function

```
bool FPerforceEditChangelistWorker::UpdateStates() const
```

AST · строки 3006–3017

```
3008 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceEditChangelistWorker::UpdateStates)
3010 Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> EditedChangelistState = GetSCCProvider().GetStateInternal(EditedChangelist);
3012 Записывает в EditedChangelistState->Description значение EditedDescription.ToString()
3013 Записывает в EditedChangelistState->Changelist значение EditedChangelist
3014 Записывает в EditedChangelistState->TimeStamp значение FDateTime::Now()
3016 Возвращает true
```

<a id="sym-152676"></a>

## FPerforceRevertUnchangedWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3019 · function

```
FName FPerforceRevertUnchangedWorker::GetName() const
```

AST · строки 3019–3022

```
3021 Возвращает "RevertUnchanged"
```

<a id="sym-152677"></a>

## FPerforceRevertUnchangedWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3024 · function

```
bool FPerforceRevertUnchangedWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 3024–3049

```
3026 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceRevertUnchangedWorker::Execute)
3028 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
3029 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
3031   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
3032   Объявляет — TArray<FString> Parameters;
3034   Вызывает Parameters.Add(TEXT("-a"))
3035   Вызывает Parameters.Add(TEXT("-c"))
3036   Вызывает Parameters.Add(InCommand.Changelist.ToString())
3038   Если (InCommand.Files.Num() > 0)
3040     Вызывает Parameters.Append(InCommand.Files)
3043   Объявляет — FP4RecordSet Records;
3044   Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("revert"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
3045   Вызывает ParseRecordSetForState(Records, OutResults)
3046   Записывает в ChangelistToUpdate значение InCommand.Changelist
3048 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152678"></a>

## FPerforceRevertUnchangedWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3051 · function

```
bool FPerforceRevertUnchangedWorker::UpdateStates() const
```

AST · строки 3051–3058

```
3053 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceRevertUnchangedWorker::UpdateStates)
3055 Объявляет — bool bUpdatedStates = UpdateCachedStates(GetSCCProvider(), OutResults);
3056 Объявляет — bool bUpdatedChangelistState = ChangelistToUpdate.IsInitialized() && RemoveFilesFromChangelist(OutResults, GetSCCProvider(), ChangelistToUpdate);
3057 Возвращает bUpdatedStates || bUpdatedChangelistState
```

<a id="sym-152679"></a>

## FPerforceReopenWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3060 · function

```
FName FPerforceReopenWorker::GetName() const
```

AST · строки 3060–3063

```
3062 Возвращает "Reopen"
```

<a id="sym-152680"></a>

## FPerforceReopenWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3065 · function

```
bool FPerforceReopenWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 3065–3078

```
3067 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceReopenWorker::Execute)
3069 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
3070 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
3072   Вызывает ReopenedFiles.Reset(InCommand.Files.Num())
3073   Записывает в InCommand.bCommandSuccessful значение RunReopenCommand(InCommand, InCommand.Files, InCommand.Changelist, &ReopenedFiles)
3074   Записывает в DestinationChangelist значение InCommand.Changelist
3077 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152681"></a>

## FPerforceReopenWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3080 · function

```
bool FPerforceReopenWorker::UpdateStates() const
```

AST · строки 3080–3106

```
3082 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceReopenWorker::UpdateStates)
3084 Объявляет — const FDateTime Now = FDateTime::Now();
3086 Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> DestinationChangelistState = GetSCCProvider().GetStateInternal(DestinationChangelist);
3089 Перебор — for (const FString& ReopenedFile : ReopenedFiles)
3091   Объявляет — TSharedRef<FPerforceSourceControlState, ESPMode::ThreadSafe> FileState = GetSCCProvider().GetStateInternal(ReopenedFile);
3094   Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> PreviousChangelist = GetSCCProvider().GetStateInternal(FileState->Changelist);
3095   Вызывает PreviousChangelist->Files.Remove(FileState)
3098   Вызывает DestinationChangelistState->Files.Add(FileState)
3101   Записывает в FileState->Changelist значение DestinationChangelist
3102   Записывает в FileState->TimeStamp значение Now
3105 Возвращает ReopenedFiles.Num() > 0
```

<a id="sym-152682"></a>

## FPerforceShelveWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3109 · function

```
FName FPerforceShelveWorker::GetName() const
```

AST · строки 3109–3112

```
3111 Возвращает "Shelve"
```

<a id="sym-152683"></a>

## FPerforceShelveWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3114 · function

```
bool FPerforceShelveWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 3114–3205

```
3116 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceShelveWorker::Execute)
3118 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
3119 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
3121   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
3123   Вызывает check(InCommand.Operation->GetName() == GetName())
3124   Объявляет — TSharedRef<FShelve, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FShelve>(InCommand.Operation);
3126   Объявляет — FPerforceSourceControlChangelist Changelist(InCommand.Changelist);
3128   Записывает в InCommand.bCommandSuccessful значение true
3132   Если (InCommand.Changelist.IsDefault())
3134     Объявляет — TArray<FString> FilesToShelve = InCommand.Files;
3137     Если (FilesToShelve.Num() == 0 && InCommand.Changelist.IsInitialized())
3139       Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> DefaultChangelistState = GetSCCProvider().GetStateInternal(InCommand.Changelist);
3140       Вызывает Algo::Transform(DefaultChangelistState->Files, FilesToShelve, [](const auto& FileState) { return FileState->GetFilename(); })
3145     Объявляет — int32 NewChangeList = Connection.CreatePendingChangelist(Operation->GetDescription(), TArray<FString>(), FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.ResultInfo);
3146     Если (NewChangeList > 0)
3148       Записывает в Changelist значение FPerforceSourceControlChangelist(NewChangeList)
3149       Записывает в InCommand.bCommandSuccessful значение RunReopenCommand(InCommand, FilesToShelve, Changelist, &MovedFiles)
3150       Записывает в ChangelistDescription значение Operation->GetDescription().ToString()
3152     Иначе
3154       Записывает в InCommand.bCommandSuccessful значение false
3158   Объявляет — FP4RecordSet Records;
3160   Если (InCommand.bCommandSuccessful)
3162     Объявляет — TArray<FString> Parameters;
3163     Вызывает Parameters.Add(TEXT("-c"))
3164     Вызывает Parameters.Add(Changelist.ToString())
3165     Вызывает Parameters.Add(TEXT("-f"))
3167     Если (InCommand.Files.Num() > 0)
3169       Вызывает Parameters.Append(InCommand.Files)
3172     Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("shelve"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
3175   Если (InCommand.bCommandSuccessful)
3177     Записывает в InChangelistToUpdate значение InCommand.Changelist
3178     Записывает в OutChangelistToUpdate значение Changelist
3180     Вызывает ParseShelvedResults(Records, OutResults)
3183     Вызывает GetDepotFileToLocalFileMap(Connection, InCommand, OutResults, OutFileMap)
3185   Иначе
3189     Если (Changelist != InCommand.Changelist)
3191       Если (MovedFiles.Num() > 0)
3193         Вызывает RunReopenCommand(InCommand, MovedFiles, InCommand.Changelist)
3196       Объявляет — TArray<FString> ChangeParams;
3197       Вызывает ChangeParams.Add(TEXT("-d"))
3198       Вызывает ChangeParams.Add(Changelist.ToString())
3199       Вызывает Connection.RunCommand(TEXT("change"), ChangeParams, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
3204 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152684"></a>

## FPerforceShelveWorker::Execute::__anon472909000b02

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3140 · function

```
FPerforceShelveWorker::Execute::__anon472909000b02(const auto& FileState)
```

Лямбда AST · строки 3140–3142

```
3140 Захват лямбды — []
3141 Возвращает FileState->GetFilename()
```

<a id="sym-152685"></a>

## FPerforceShelveWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3207 · function

```
bool FPerforceShelveWorker::UpdateStates() const
```

AST · строки 3207–3240

```
3209 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceShelveWorker::UpdateStates)
3211 Объявляет — bool bMovedFiles = false;
3214 Если (InChangelistToUpdate != OutChangelistToUpdate && MovedFiles.Num() > 0)
3216   Объявляет — const FDateTime Now = FDateTime::Now();
3217   Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> SourceChangelistState = GetSCCProvider().GetStateInternal(InChangelistToUpdate);
3218   Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> DestinationChangelistState = GetSCCProvider().GetStateInternal(OutChangelistToUpdate);
3220   Записывает в DestinationChangelistState->Changelist значение OutChangelistToUpdate
3221   Записывает в DestinationChangelistState->Description значение ChangelistDescription
3222   Записывает в DestinationChangelistState->bHasShelvedFiles значение true
3224   Перебор — for (const FString& MovedFile : MovedFiles)
3226     Объявляет — TSharedRef<FPerforceSourceControlState, ESPMode::ThreadSafe> FileState = GetSCCProvider().GetStateInternal(MovedFile);
3228     Вызывает SourceChangelistState->Files.Remove(FileState)
3229     Вызывает DestinationChangelistState->Files.Add(FileState)
3230     Записывает в FileState->Changelist значение OutChangelistToUpdate
3231     Записывает в FileState->TimeStamp значение Now
3234   Записывает в bMovedFiles значение true
3237 Объявляет — const bool bAddedShelvedFilesToChangelist = (OutResults.Num() > 0 && AddShelvedFilesToChangelist(GetSCCProvider(), OutResults, OutFileMap, OutChangelistToUpdate));
3239 Возвращает bMovedFiles || bAddedShelvedFilesToChangelist
```

<a id="sym-152686"></a>

## FPerforceDeleteShelveWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3243 · function

```
FName FPerforceDeleteShelveWorker::GetName() const
```

AST · строки 3243–3246

```
3245 Возвращает "DeleteShelved"
```

<a id="sym-152687"></a>

## FPerforceDeleteShelveWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3248 · function

```
bool FPerforceDeleteShelveWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 3248–3278

```
3250 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceDeleteShelveWorker::Execute)
3252 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
3253 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
3255   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
3256   Объявляет — TArray<FString> Parameters;
3257   Вызывает Parameters.Add(TEXT("-d"))
3258   Вызывает Parameters.Add(TEXT("-c"))
3259   Вызывает Parameters.Add(InCommand.Changelist.ToString())
3261   Если (InCommand.Files.Num() > 0)
3263     Вызывает Parameters.Append(InCommand.Files)
3266   Объявляет — FP4RecordSet Records;
3267   Вызывает Connection.RunCommand(TEXT("shelve"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
3268   Записывает в InCommand.bCommandSuccessful значение (InCommand.ResultInfo.ErrorMessages.Num() == 0)
3270   Если (InCommand.bCommandSuccessful)
3272     Записывает в ChangelistToUpdate значение InCommand.Changelist
3273     Записывает в FilesToRemove значение InCommand.Files
3277 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152688"></a>

## FPerforceDeleteShelveWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3280 · function

```
bool FPerforceDeleteShelveWorker::UpdateStates() const
```

AST · строки 3280–3304

```
3282 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceDeleteShelveWorker::UpdateStates)
3284 Если (ChangelistToUpdate.IsInitialized())
3286   Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = GetSCCProvider().GetStateInternal(ChangelistToUpdate);
3288   Если (FilesToRemove.Num() > 0)
3290     Объявляет — bool bRemovedFiles = false;
3291     Перебор — for (const FString& FileToRemove : FilesToRemove)
3293       Обновляет bRemovedFiles операцией |= с ChangelistState->ShelvedFiles.Remove(FileToRemove) > 0
3295     Возвращает bRemovedFiles
3298   Объявляет — bool bHadShelvedFiles = (ChangelistState->ShelvedFiles.Num() > 0);
3299   Вызывает ChangelistState->ShelvedFiles.Reset()
3300   Возвращает bHadShelvedFiles
3303 Возвращает false
```

<a id="sym-152689"></a>

## FPerforceUnshelveWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3307 · function

```
FName FPerforceUnshelveWorker::GetName() const
```

AST · строки 3307–3310

```
3309 Возвращает "Unshelve"
```

<a id="sym-152690"></a>

## FPerforceUnshelveWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3312 · function

```
bool FPerforceUnshelveWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 3312–3348

```
3314 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceUnshelveWorker::Execute)
3316 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
3317 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
3319   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
3320   Объявляет — TArray<FString> Parameters;
3322   Вызывает Parameters.Add(TEXT("-s"))
3323   Вызывает Parameters.Add(InCommand.Changelist.ToString())
3324   Вызывает Parameters.Add(TEXT("-f"))
3325   Вызывает Parameters.Add(TEXT("-c"))
3326   Вызывает Parameters.Add(InCommand.Changelist.ToString())
3328   Если (InCommand.Files.Num() > 0)
3330     Вызывает Parameters.Append(InCommand.Files)
3333   Объявляет — FP4RecordSet Records;
3335   Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("unshelve"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
3337   Если (InCommand.bCommandSuccessful && Records.Num() > 0)
3342     Записывает в ChangelistToUpdate значение InCommand.Changelist
3343     Вызывает GetOpenedFilesInChangelist(Connection, InCommand, ChangelistToUpdate, ChangelistFilesStates)
3347 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152691"></a>

## FPerforceUnshelveWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3350 · function

```
bool FPerforceUnshelveWorker::UpdateStates() const
```

AST · строки 3350–3375

```
3352 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceUnshelveWorker::UpdateStates)
3354 Если (ChangelistToUpdate.IsInitialized() && ChangelistFilesStates.Num() > 0)
3356   Объявляет — const FDateTime Now = FDateTime::Now();
3358   Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> ChangelistState = GetSCCProvider().GetStateInternal(ChangelistToUpdate);
3360   Вызывает ChangelistState->Files.Reset(ChangelistFilesStates.Num())
3361   Перебор — for (const auto& FileState : ChangelistFilesStates)
3363     Объявляет — TSharedRef<FPerforceSourceControlState, ESPMode::ThreadSafe> CachedFileState = GetSCCProvider().GetStateInternal(FileState.LocalFilename);
3364     Вызывает CachedFileState->Update(FileState, &Now)
3366     Вызывает ChangelistState->Files.AddUnique(CachedFileState)
3369   Возвращает true
3371 Иначе
3373   Возвращает false
```

<a id="sym-152692"></a>

## FPerforceDownloadFileWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3377 · function

```
FName FPerforceDownloadFileWorker::GetName() const
```

AST · строки 3377–3380

```
3379 Возвращает "DownloadFile"
```

<a id="sym-152693"></a>

## FPerforceDownloadFileWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3382 · function

```
bool FPerforceDownloadFileWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 3382–3495

```
3384 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceDownloadFileWorker::Execute)
3386 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
3388 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
3390   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
3393   Объявляет — TSharedRef<FDownloadFile, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FDownloadFile>(InCommand.Operation);
3395   Объявляет — TArray<FString> Parameters;
3396   Объявляет — FP4RecordSet Records;
3398   Объявляет — const FString TargetDirectory = Operation->GetTargetDirectory();
3400   Если (TargetDirectory.IsEmpty())
3403     Вызывает Parameters.Add(TEXT("-q"))
3404     Вызывает Parameters.Append(InCommand.Files)
3406     Объявляет — TArray<FSharedBuffer> FilesData;
3407     Объявляет — const ERunCommandFlags Flags = Operation->ShouldLogToStdOutput() ? ERunCommandFlags::Default : ERunCommandFlags::DisableCommandLogging;
3409     Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand( TEXT("print"), Parameters, Records, &FilesData, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped, Flags)
3413     Объявляет — const bool bMoveToInfo = true;
3414     Вызывает RemoveRedundantErrors(InCommand, TEXT(" - no such file(s)."), bMoveToInfo)
3415     Вызывает RemoveRedundantErrors(InCommand, TEXT(" - file(s) not on client"), bMoveToInfo)
3416     Вызывает RemoveRedundantErrors(InCommand, TEXT("' is not under client's root '"), bMoveToInfo)
3417     Вызывает RemoveRedundantErrors(InCommand, TEXT(" - no file(s) at that changelist number."), bMoveToInfo)
3418     Вызывает ReplaceErrors(InCommand, TEXT(" - must refer to client"), TEXT(" - no such depot!"), bMoveToInfo)
3420     Если (!InCommand.ResultInfo.ErrorMessages.IsEmpty() || (InCommand.Files.Num() != FilesData.Num()))
3422       Записывает в InCommand.bCommandSuccessful значение false
3425     Если (InCommand.bCommandSuccessful)
3427       Вызывает check(InCommand.Files.Num() == FilesData.Num())
3429       Цикл — for (int32 Index = 0; Index < InCommand.Files.Num(); ++Index)
3431         Вызывает Operation->__Internal_AddFileData(InCommand.Files[Index], FilesData[Index])
3435   Иначе
3438     Перебор — for (const FString& TargetFilePath : InCommand.Files)
3443       Вызывает Parameters.Add(TEXT("-o"))
3444       Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(TargetFilePath);
3445       Объявляет — const FString TempFilePath = FPaths::CreateTempFilename(*FPaths::ProjectSavedDir(), *BaseFilename.Left(32));
3446       Вызывает Parameters.Add(TempFilePath)
3448       Вызывает Parameters.Add(TEXT("-q"))
3449       Вызывает Parameters.Add(TargetFilePath)
3451       Объявляет — const ERunCommandFlags Flags = Operation->ShouldLogToStdOutput() ? ERunCommandFlags::Default : ERunCommandFlags::DisableCommandLogging;
3453       Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand( TEXT("print"), Parameters, Records, nullptr, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped, Flags)
3457       Объявляет — const bool bMoveToInfo = true;
3458       Вызывает RemoveRedundantErrors(InCommand, TEXT(" - no such file(s)."), bMoveToInfo)
3459       Вызывает RemoveRedundantErrors(InCommand, TEXT(" - file(s) not on client"), bMoveToInfo)
3460       Вызывает RemoveRedundantErrors(InCommand, TEXT("' is not under client's root '"), bMoveToInfo)
3461       Вызывает RemoveRedundantErrors(InCommand, TEXT(" - no file(s) at that changelist number."), bMoveToInfo)
3462       Вызывает ReplaceErrors(InCommand, TEXT(" - must refer to client"), TEXT(" - no such depot!"), bMoveToInfo)
3464       Если (InCommand.bCommandSuccessful)
3468         Если (IFileManager::Get().FileExists(*TempFilePath))
3470           Объявляет — const FString FinalTargetPath = TargetDirectory / FPaths::GetCleanFilename(TargetFilePath);
3471           Если (IFileManager::Get().Move(*FinalTargetPath, *TempFilePath) == false)
3474             Объявляет — const FString ErrorMsg = FString::Printf(TEXT("Failed to move '%s' to '%s'"), *TempFilePath, *FinalTargetPath);
3475             Вызывает InCommand.ResultInfo.ErrorMessages.Add(FText::FromString(ErrorMsg))
3476             Записывает в InCommand.bCommandSuccessful значение false
3479         Иначе
3482           Объявляет — const FString ErrorMsg = FString::Printf(TEXT("Failed to download '%s' to '%s'"), *TargetFilePath, *TempFilePath);
3483           Вызывает InCommand.ResultInfo.ErrorMessages.Add(FText::FromString(ErrorMsg))
3484           Записывает в InCommand.bCommandSuccessful значение false
3489       Вызывает Parameters.Reset()
3490       Вызывает Records.Reset()
3494 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152694"></a>

## FPerforceDownloadFileWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3497 · function

```
bool FPerforceDownloadFileWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3497–3502

```
3501 Возвращает false
```

<a id="sym-152695"></a>

## FPerforceRevisionInfoWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3504 · function

```
FName FPerforceRevisionInfoWorker::GetName() const
```

AST · строки 3504–3507

```
3506 Возвращает "GetSourceControlRevisionInfo"
```

<a id="sym-152696"></a>

## FPerforceRevisionInfoWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3509 · function

```
bool FPerforceRevisionInfoWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 3509–3554

```
3511 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceRevisionInfoWorker::Execute)
3513 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
3515 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
3517   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
3520   Объявляет — TSharedRef<FGetSourceControlRevisionInfo, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FGetSourceControlRevisionInfo>(InCommand.Operation);
3522   Объявляет — TArray<FString> Parameters;
3523   Объявляет — FP4RecordSet Records;
3526   Перебор — for (const FString& TargetFilePath : InCommand.Files)
3528     Вызывает Parameters.Add(TEXT("-t"))
3530     Вызывает Parameters.Add(TEXT("-m"))
3531     Вызывает Parameters.Add(TEXT("1"))
3533     Вызывает Parameters.Add(TargetFilePath)
3535     Объявляет — const ERunCommandFlags Flags = Operation->ShouldLogToStdOutput() ? ERunCommandFlags::Default : ERunCommandFlags::DisableCommandLogging;
3538     Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("changes"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
3540     Если (InCommand.bCommandSuccessful)
3542       Вызывает Operation->InternalSetResults( Records[0]["change"], {FDateTime(1970, 1, 1, 0, 0, 0, 0) + FTimespan::FromSeconds(FCString::Atoi(*Records[0]["time"]))}, Records[0]["user"])
3549     Вызывает Parameters.Reset()
3550     Вызывает Records.Reset()
3553 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152697"></a>

## FPerforceRevisionInfoWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3556 · function

```
bool FPerforceRevisionInfoWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3556–3561

```
3560 Возвращает false
```

<a id="sym-152698"></a>

## FPerforceCreateWorkspaceWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3563 · function

```
FName FPerforceCreateWorkspaceWorker::GetName() const
```

AST · строки 3563–3566

```
3565 Возвращает "CreateWorkspace"
```

<a id="sym-152699"></a>

## FPerforceCreateWorkspaceWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3568 · function

```
bool FPerforceCreateWorkspaceWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 3568–3632

```
3570 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceCreateWorkspaceWorker::Execute)
3572 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
3574 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
3576   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
3578   Объявляет — TSharedRef<FCreateWorkspace, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FCreateWorkspace>(InCommand.Operation);
3583   Если (!Operation->GetWorkspaceStream().IsEmpty() && !Operation->GetClientView().IsEmpty())
3585     Объявляет — FText ErrorMsg = LOCTEXT("WorkspaceInvalidSetup", "Cannot create a workspace for a stream and apply a client view at the same time");
3587     Вызывает InCommand.ResultInfo.ErrorMessages.Add(ErrorMsg)
3588     Записывает в InCommand.bCommandSuccessful значение false
3590     Возвращает InCommand.bCommandSuccessful
3593   Объявляет — TStringBuilder<2048> ClientDesc;
3595   Операция — ClientDesc << TEXT("Client:\t") << Operation->GetWorkspaceName() << TEXT("\n\n")
3596   Операция — ClientDesc << TEXT("Owner:\t") << Connection.GetUser() << TEXT("\n\n")
3598   Если (!Operation->GetWorkspaceDescription().IsEmpty())
3600     Операция — ClientDesc << TEXT("Description:\n\t") << Operation->GetWorkspaceDescription() << TEXT("\n\n")
3603   Операция — ClientDesc << TEXT("Root:\t") << Operation->GetWorkspaceRoot() << TEXT("\n\n")
3605   Если (!Operation->GetWorkspaceStream().IsEmpty())
3607     Операция — ClientDesc << TEXT("Stream:\t") << Operation->GetWorkspaceStream() << TEXT("\n\n")
3610   Если (!Operation->GetClientView().IsEmpty())
3612     Операция — ClientDesc << TEXT("View:\t\n")
3614     Перебор — for (const FCreateWorkspace::FClientViewMapping& Mapping : Operation->GetClientView())
3616       Операция — ClientDesc << TEXT("\t") << Mapping.Key
3617       Операция — ClientDesc << TEXT(" ")
3618       Операция — ClientDesc << Mapping.Value << TEXT("\n")
3621     Операция — ClientDesc << TEXT("\n")
3624   Вызывает AddType(*Operation, ClientDesc)
3626   Записывает в InCommand.bCommandSuccessful значение Connection.CreateWorkspace( ClientDesc, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.ResultInfo)
3631 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152700"></a>

## FPerforceCreateWorkspaceWorker::AddType

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3634 · function

```
void FPerforceCreateWorkspaceWorker::AddType(const FCreateWorkspace & Operation,FStringBuilderBase & ClientDesc)
```

AST · строки 3634–3654

```
3636 Операция — ClientDesc << TEXT("Type:\t")
3638 Выбор ветви — switch (Operation.GetType())
3640   Ветка FCreateWorkspace::EType::Writeable
3641     Операция — ClientDesc << TEXT("writeable")
3642     Выходит из ближайшего цикла или switch — break;
3643   Ветка FCreateWorkspace::EType::ReadOnly
3644     Операция — ClientDesc << TEXT("readonly")
3645     Выходит из ближайшего цикла или switch — break;
3646   Ветка FCreateWorkspace::EType::Partitioned
3647     Операция — ClientDesc << TEXT("partitioned")
3648     Выходит из ближайшего цикла или switch — break;
3649   Ветка default
3650     Вызывает checkNoEntry()
3653 Операция — ClientDesc << TEXT("\n")
```

<a id="sym-152701"></a>

## FPerforceCreateWorkspaceWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3657 · function

```
bool FPerforceCreateWorkspaceWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3657–3660

```
3659 Возвращает false
```

<a id="sym-152702"></a>

## FPerforceDeleteWorkspaceWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3662 · function

```
FName FPerforceDeleteWorkspaceWorker::GetName() const
```

AST · строки 3662–3665

```
3664 Возвращает "DeleteWorkspace"
```

<a id="sym-152703"></a>

## FPerforceDeleteWorkspaceWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3667 · function

```
bool FPerforceDeleteWorkspaceWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 3667–3704

```
3669 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceDeleteWorkspaceWorker::Execute)
3671 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
3673 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
3675   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
3677   Объявляет — TSharedRef<FDeleteWorkspace, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FDeleteWorkspace>(InCommand.Operation);
3679   Объявляет — TArray<FString> Parameters;
3680   Вызывает Parameters.Add(TEXT("-d"))
3681   Вызывает Parameters.Add(Operation->GetWorkspaceName())
3683   Объявляет — FP4RecordSet Records;
3687   Объявляет — const ERunCommandFlags RunFlags = ERunCommandFlags::Quiet;
3689   Вызывает Connection.RunCommand( TEXT("client"), Parameters, Records, nullptr, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped, RunFlags)
3700   Записывает в InCommand.bCommandSuccessful значение InCommand.ResultInfo.ErrorMessages.IsEmpty()
3703 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152704"></a>

## FPerforceDeleteWorkspaceWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3706 · function

```
bool FPerforceDeleteWorkspaceWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3706–3709

```
3708 Возвращает false
```

<a id="sym-152705"></a>

## FPerforceGetChangelistDetailsWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3711 · function

```
FName FPerforceGetChangelistDetailsWorker::GetName() const
```

AST · строки 3711–3714

```
3713 Возвращает "GetChangelistDetails"
```

<a id="sym-152706"></a>

## FPerforceGetChangelistDetailsWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3716 · function

```
bool FPerforceGetChangelistDetailsWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 3716–3757

```
3718 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceGetChangelistDetailsWorker::Execute)
3720 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
3722 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
3724   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
3725   Объявляет — TSharedRef<FGetChangelistDetails, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FGetChangelistDetails>(InCommand.Operation);
3727   Объявляет — TArray<FString> Parameters;
3728   Вызывает Parameters.Add(TEXT("-s"))
3729   Вызывает Parameters.Add(TEXT("-S"))
3730   Вызывает Parameters.Add(Operation->GetChangelistNumber())
3732   Объявляет — FP4RecordSet Records;
3733   Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("describe"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
3735   Если (InCommand.bCommandSuccessful)
3737     Объявляет — TArray<TMap<FString, FString>> ChangelistRecord;
3738     Вызывает ChangelistRecord.Reserve(Records.Num())
3740     Перебор — for (FP4Record& P4Record : Records)
3742       Объявляет — TMap<FString, FString> Record;
3744       Перебор — for (TPair<FString, FString>& P4RecordPair : P4Record)
3746         Вызывает Record.Add(MoveTemp(P4RecordPair))
3749       Вызывает ChangelistRecord.Add(MoveTemp(Record))
3752     Вызывает Operation->SetChangelistDetails(MoveTemp(ChangelistRecord))
3756 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152707"></a>

## FPerforceGetChangelistDetailsWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3759 · function

```
bool FPerforceGetChangelistDetailsWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3759–3762

```
3761 Возвращает false
```

<a id="sym-152708"></a>

## FPerforceGetFileWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3764 · function

```
FName FPerforceGetFileWorker::GetName() const
```

AST · строки 3764–3767

```
3766 Возвращает "GetFile"
```

<a id="sym-152709"></a>

## FPerforceGetFileWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3769 · function

```
bool FPerforceGetFileWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 3769–3798

```
3771 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceGetChangelistDetailsWorker::FPerforceGetFileWorker)
3773 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
3775 Если (InCommand.IsCanceled() || !ScopedConnection.IsValid())
3777   Возвращает false
3780 Объявляет — TSharedRef<FGetFile, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FGetFile>(InCommand.Operation);
3782 Объявляет — FPerforceSourceControlRevision Revision(GetSCCProvider());
3784 Записывает в Revision.FileName значение Operation->GetDepotFilePath()
3785 Записывает в Revision.ChangelistNumber значение FCString::Atoi(*Operation->GetChangelistNumber())
3786 Записывает в Revision.RevisionNumber значение FCString::Atoi(*Operation->GetRevisionNumber())
3787 Записывает в Revision.bIsShelve значение Operation->IsShelve()
3789 Объявляет — FString OutFilename;
3790 Записывает в InCommand.bCommandSuccessful значение Revision.Get(OutFilename, ScopedConnection.GetConnection())
3792 Если (InCommand.bCommandSuccessful)
3794   Вызывает Operation->SetOutPackageFilename(OutFilename)
3797 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152710"></a>

## FPerforceGetFileWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3800 · function

```
bool FPerforceGetFileWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3800–3803

```
3802 Возвращает false
```

<a id="sym-152711"></a>

## FPerforceWhereWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3805 · function

```
FName FPerforceWhereWorker::GetName() const
```

AST · строки 3805–3808

```
3807 Возвращает "Where"
```

<a id="sym-152712"></a>

## FPerforceWhereWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3810 · function

```
bool FPerforceWhereWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

AST · строки 3810–3851

```
3812 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceWhereWorker::Execute)
3814 Объявляет — FScopedPerforceConnection ScopedConnection(InCommand);
3816 Если (!InCommand.IsCanceled() && ScopedConnection.IsValid())
3818   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
3819   Объявляет — TSharedRef<FWhere, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FWhere>(InCommand.Operation);
3821   Объявляет — TArray<FString> Parameters;
3822   Вызывает Parameters.Append(InCommand.Files)
3824   Объявляет — FP4RecordSet Records;
3825   Записывает в InCommand.bCommandSuccessful значение Connection.RunCommand(TEXT("where"), Parameters, Records, InCommand.ResultInfo, FOnIsCancelled::CreateRaw(&InCommand, &FPerforceSourceControlCommand::IsCanceled), InCommand.bConnectionDropped)
3827   Если (InCommand.bCommandSuccessful)
3829     Объявляет — TArray<FWhere::FileInfo> Files;
3830     Вызывает Files.Reserve(Records.Num())
3832     Перебор — for (FP4Record& P4Record : Records)
3834       Объявляет — const FString* LocalPath = P4Record.Find("path");
3835       Объявляет — const FString* RemotePath = P4Record.Find("depotFile");
3837       Если (ensure(LocalPath) && ensure(RemotePath))
3839         Объявляет — FWhere::FileInfo FileInfo;
3840         Записывает в FileInfo.LocalPath значение FPaths::CreateStandardFilename(*LocalPath)
3841         Записывает в FileInfo.RemotePath значение *RemotePath
3842         Вызывает Files.Emplace(MoveTemp(FileInfo))
3846     Вызывает Operation->SetFiles(MoveTemp(Files))
3850 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-152713"></a>

## FPerforceWhereWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.cpp, строка 3853 · function

```
bool FPerforceWhereWorker::UpdateStates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3853–3856

```
3855 Возвращает false
```

<a id="sym-152714"></a>

## FPerforceConnectWorker::FPerforceConnectWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 17 · function

```
FPerforceConnectWorker::FPerforceConnectWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 17–19

```
18 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
19 Пустое тело функции.
```

<a id="sym-152715"></a>

## FPerforceConnectWorker::~FPerforceConnectWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 20 · prototype

```
FPerforceConnectWorker::~FPerforceConnectWorker()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152716"></a>

## FPerforceConnectWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 23 · prototype

```
FName FPerforceConnectWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152590)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152717"></a>

## FPerforceConnectWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 24 · prototype

```
bool FPerforceConnectWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152591)

<a id="sym-152718"></a>

## FPerforceConnectWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 25 · prototype

```
bool FPerforceConnectWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152592)

<a id="sym-152719"></a>

## FPerforceCheckOutWorker::FPerforceCheckOutWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 31 · function

```
FPerforceCheckOutWorker::FPerforceCheckOutWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 31–34

```
32 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider) , InChangelist(FPerforceSourceControlChangelist::DefaultChangelist)
34 Пустое тело функции.
```

<a id="sym-152720"></a>

## FPerforceCheckOutWorker::~FPerforceCheckOutWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 35 · prototype

```
FPerforceCheckOutWorker::~FPerforceCheckOutWorker()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152721"></a>

## FPerforceCheckOutWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 38 · prototype

```
FName FPerforceCheckOutWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152593)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152722"></a>

## FPerforceCheckOutWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 39 · prototype

```
bool FPerforceCheckOutWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152594)

<a id="sym-152723"></a>

## FPerforceCheckOutWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 40 · prototype

```
bool FPerforceCheckOutWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152595)

<a id="sym-152724"></a>

## FPerforceCheckInWorker::FPerforceCheckInWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 51 · function

```
FPerforceCheckInWorker::FPerforceCheckInWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 51–53

```
52 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
53 Пустое тело функции.
```

<a id="sym-152725"></a>

## FPerforceCheckInWorker::~FPerforceCheckInWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 54 · prototype

```
FPerforceCheckInWorker::~FPerforceCheckInWorker()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152726"></a>

## FPerforceCheckInWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 57 · prototype

```
FName FPerforceCheckInWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152596)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152727"></a>

## FPerforceCheckInWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 58 · prototype

```
bool FPerforceCheckInWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152602)

<a id="sym-152728"></a>

## FPerforceCheckInWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 59 · prototype

```
bool FPerforceCheckInWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152604)

<a id="sym-152729"></a>

## FPerforceGetFileListWorker::FPerforceGetFileListWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 78 · function

```
FPerforceGetFileListWorker::FPerforceGetFileListWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 78–80

```
79 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
80 Пустое тело функции.
```

<a id="sym-152730"></a>

## FPerforceGetFileListWorker::~FPerforceGetFileListWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 81 · prototype

```
FPerforceGetFileListWorker::~FPerforceGetFileListWorker()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152731"></a>

## FPerforceGetFileListWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 84 · prototype

```
FName FPerforceGetFileListWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152605)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152732"></a>

## FPerforceGetFileListWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 85 · prototype

```
bool FPerforceGetFileListWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152607)

<a id="sym-152733"></a>

## FPerforceGetFileListWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 86 · prototype

```
bool FPerforceGetFileListWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152608)

<a id="sym-152734"></a>

## FPerforceMarkForAddWorker::FPerforceMarkForAddWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 96 · function

```
FPerforceMarkForAddWorker::FPerforceMarkForAddWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 96–99

```
97 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider) , InChangelist(FPerforceSourceControlChangelist::DefaultChangelist)
99 Пустое тело функции.
```

<a id="sym-152735"></a>

## FPerforceMarkForAddWorker::~FPerforceMarkForAddWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 100 · prototype

```
FPerforceMarkForAddWorker::~FPerforceMarkForAddWorker()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152736"></a>

## FPerforceMarkForAddWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 103 · prototype

```
FName FPerforceMarkForAddWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152609)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152737"></a>

## FPerforceMarkForAddWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 104 · prototype

```
bool FPerforceMarkForAddWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152610)

<a id="sym-152738"></a>

## FPerforceMarkForAddWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 105 · prototype

```
bool FPerforceMarkForAddWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152611)

<a id="sym-152739"></a>

## FPerforceDeleteWorker::FPerforceDeleteWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 116 · function

```
FPerforceDeleteWorker::FPerforceDeleteWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 116–119

```
117 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider) , Changelist(FPerforceSourceControlChangelist::DefaultChangelist)
119 Пустое тело функции.
```

<a id="sym-152740"></a>

## FPerforceDeleteWorker::~FPerforceDeleteWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 120 · prototype

```
FPerforceDeleteWorker::~FPerforceDeleteWorker()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152741"></a>

## FPerforceDeleteWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 123 · prototype

```
FName FPerforceDeleteWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152612)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152742"></a>

## FPerforceDeleteWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 124 · prototype

```
bool FPerforceDeleteWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152613)

<a id="sym-152743"></a>

## FPerforceDeleteWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 125 · prototype

```
bool FPerforceDeleteWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152614)

<a id="sym-152744"></a>

## FPerforceRevertWorker::FPerforceRevertWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 136 · function

```
FPerforceRevertWorker::FPerforceRevertWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 136–138

```
137 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
138 Пустое тело функции.
```

<a id="sym-152745"></a>

## FPerforceRevertWorker::~FPerforceRevertWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 139 · prototype

```
FPerforceRevertWorker::~FPerforceRevertWorker()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152746"></a>

## FPerforceRevertWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 142 · prototype

```
FName FPerforceRevertWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152615)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152747"></a>

## FPerforceRevertWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 143 · prototype

```
bool FPerforceRevertWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152616)

<a id="sym-152748"></a>

## FPerforceRevertWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 144 · prototype

```
bool FPerforceRevertWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152617)

<a id="sym-152749"></a>

## FPerforceSyncWorker::FPerforceSyncWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 157 · function

```
FPerforceSyncWorker::FPerforceSyncWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 157–159

```
158 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
159 Пустое тело функции.
```

<a id="sym-152750"></a>

## FPerforceSyncWorker::~FPerforceSyncWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 160 · prototype

```
FPerforceSyncWorker::~FPerforceSyncWorker()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152751"></a>

## FPerforceSyncWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 163 · prototype

```
FName FPerforceSyncWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152618)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152752"></a>

## FPerforceSyncWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 164 · prototype

```
bool FPerforceSyncWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152620)

<a id="sym-152753"></a>

## FPerforceSyncWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 165 · prototype

```
bool FPerforceSyncWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152621)

<a id="sym-152754"></a>

## FPerforceUpdateStatusWorker::FPerforceUpdateStatusWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 175 · function

```
FPerforceUpdateStatusWorker::FPerforceUpdateStatusWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 175–177

```
176 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
177 Пустое тело функции.
```

<a id="sym-152755"></a>

## FPerforceUpdateStatusWorker::~FPerforceUpdateStatusWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 178 · prototype

```
FPerforceUpdateStatusWorker::~FPerforceUpdateStatusWorker()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152756"></a>

## FPerforceUpdateStatusWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 181 · prototype

```
FName FPerforceUpdateStatusWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152633)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152757"></a>

## FPerforceUpdateStatusWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 182 · prototype

```
bool FPerforceUpdateStatusWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152634)

<a id="sym-152758"></a>

## FPerforceUpdateStatusWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 183 · prototype

```
bool FPerforceUpdateStatusWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152635)

<a id="sym-152759"></a>

## FPerforceGetWorkspacesWorker::FPerforceGetWorkspacesWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 205 · function

```
FPerforceGetWorkspacesWorker::FPerforceGetWorkspacesWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 205–207

```
206 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
207 Пустое тело функции.
```

<a id="sym-152760"></a>

## FPerforceGetWorkspacesWorker::~FPerforceGetWorkspacesWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 208 · prototype

```
FPerforceGetWorkspacesWorker::~FPerforceGetWorkspacesWorker()
```

Явное объявление · строки 208–208

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152761"></a>

## FPerforceGetWorkspacesWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 211 · prototype

```
FName FPerforceGetWorkspacesWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152636)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152762"></a>

## FPerforceGetWorkspacesWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 212 · prototype

```
bool FPerforceGetWorkspacesWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152637)

<a id="sym-152763"></a>

## FPerforceGetWorkspacesWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 213 · prototype

```
bool FPerforceGetWorkspacesWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152638)

<a id="sym-152764"></a>

## FPerforceGetProjectWorkspacesWorker::FPerforceGetProjectWorkspacesWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 219 · function

```
FPerforceGetProjectWorkspacesWorker::FPerforceGetProjectWorkspacesWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 219–221

```
220 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
221 Пустое тело функции.
```

<a id="sym-152765"></a>

## FPerforceGetProjectWorkspacesWorker::~FPerforceGetProjectWorkspacesWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 222 · prototype

```
FPerforceGetProjectWorkspacesWorker::~FPerforceGetProjectWorkspacesWorker()
```

Явное объявление · строки 222–222

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152766"></a>

## FPerforceGetProjectWorkspacesWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 225 · prototype

```
FName FPerforceGetProjectWorkspacesWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152639)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152767"></a>

## FPerforceGetProjectWorkspacesWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 226 · prototype

```
bool FPerforceGetProjectWorkspacesWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152640)

<a id="sym-152768"></a>

## FPerforceGetProjectWorkspacesWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 227 · prototype

```
bool FPerforceGetProjectWorkspacesWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152641)

<a id="sym-152769"></a>

## FPerforceGetPendingChangelistsWorker::FPerforceGetPendingChangelistsWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 233 · function

```
FPerforceGetPendingChangelistsWorker::FPerforceGetPendingChangelistsWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 233–235

```
234 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
235 Пустое тело функции.
```

<a id="sym-152770"></a>

## FPerforceGetPendingChangelistsWorker::~FPerforceGetPendingChangelistsWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 236 · prototype

```
FPerforceGetPendingChangelistsWorker::~FPerforceGetPendingChangelistsWorker()
```

Явное объявление · строки 236–236

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152771"></a>

## FPerforceGetPendingChangelistsWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 239 · prototype

```
FName FPerforceGetPendingChangelistsWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152642)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152772"></a>

## FPerforceGetPendingChangelistsWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 240 · prototype

```
bool FPerforceGetPendingChangelistsWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152646)

<a id="sym-152773"></a>

## FPerforceGetPendingChangelistsWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 241 · prototype

```
bool FPerforceGetPendingChangelistsWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152654)

<a id="sym-152774"></a>

## FPerforceCopyWorker::FPerforceCopyWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 258 · function

```
FPerforceCopyWorker::FPerforceCopyWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 258–260

```
259 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
260 Пустое тело функции.
```

<a id="sym-152775"></a>

## FPerforceCopyWorker::~FPerforceCopyWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 261 · prototype

```
FPerforceCopyWorker::~FPerforceCopyWorker()
```

Явное объявление · строки 261–261

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152776"></a>

## FPerforceCopyWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 264 · prototype

```
FName FPerforceCopyWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152657)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152777"></a>

## FPerforceCopyWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 265 · prototype

```
bool FPerforceCopyWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152658)

<a id="sym-152778"></a>

## FPerforceCopyWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 266 · prototype

```
bool FPerforceCopyWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152659)

<a id="sym-152779"></a>

## FPerforceResolveWorker::FPerforceResolveWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 276 · function

```
FPerforceResolveWorker::FPerforceResolveWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 276–278

```
277 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
278 Пустое тело функции.
```

<a id="sym-152780"></a>

## FPerforceResolveWorker::~FPerforceResolveWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 280 · prototype

```
FPerforceResolveWorker::~FPerforceResolveWorker()
```

Явное объявление · строки 280–280

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152781"></a>

## FPerforceResolveWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 282 · prototype

```
FName FPerforceResolveWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152660)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152782"></a>

## FPerforceResolveWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 283 · prototype

```
bool FPerforceResolveWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152661)

<a id="sym-152783"></a>

## FPerforceResolveWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 284 · prototype

```
bool FPerforceResolveWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152662)

<a id="sym-152784"></a>

## FPerforceChangeStatusWorker::FPerforceChangeStatusWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 292 · function

```
FPerforceChangeStatusWorker::FPerforceChangeStatusWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 292–294

```
293 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
294 Пустое тело функции.
```

<a id="sym-152785"></a>

## FPerforceChangeStatusWorker::~FPerforceChangeStatusWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 295 · prototype

```
FPerforceChangeStatusWorker::~FPerforceChangeStatusWorker()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152786"></a>

## FPerforceChangeStatusWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 298 · prototype

```
FName FPerforceChangeStatusWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152663)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152787"></a>

## FPerforceChangeStatusWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 299 · prototype

```
bool FPerforceChangeStatusWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152664)

<a id="sym-152788"></a>

## FPerforceChangeStatusWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 300 · prototype

```
bool FPerforceChangeStatusWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152665)

<a id="sym-152789"></a>

## FPerforceNewChangelistWorker::FPerforceNewChangelistWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 306 · prototype

```
FPerforceNewChangelistWorker::FPerforceNewChangelistWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

[Разбор связанной реализации](symbols-0153.md#sym-152666)

<a id="sym-152790"></a>

## FPerforceNewChangelistWorker::~FPerforceNewChangelistWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 307 · prototype

```
FPerforceNewChangelistWorker::~FPerforceNewChangelistWorker()
```

Явное объявление · строки 307–307

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152791"></a>

## FPerforceNewChangelistWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 310 · prototype

```
FName FPerforceNewChangelistWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152667)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152792"></a>

## FPerforceNewChangelistWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 311 · prototype

```
bool FPerforceNewChangelistWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152668)

<a id="sym-152793"></a>

## FPerforceNewChangelistWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 312 · prototype

```
bool FPerforceNewChangelistWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152669)

<a id="sym-152794"></a>

## FPerforceDeleteChangelistWorker::FPerforceDeleteChangelistWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 326 · function

```
FPerforceDeleteChangelistWorker::FPerforceDeleteChangelistWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 326–328

```
327 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
328 Пустое тело функции.
```

<a id="sym-152795"></a>

## FPerforceDeleteChangelistWorker::~FPerforceDeleteChangelistWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 329 · prototype

```
FPerforceDeleteChangelistWorker::~FPerforceDeleteChangelistWorker()
```

Явное объявление · строки 329–329

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152796"></a>

## FPerforceDeleteChangelistWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 332 · prototype

```
FName FPerforceDeleteChangelistWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152670)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152797"></a>

## FPerforceDeleteChangelistWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 333 · prototype

```
bool FPerforceDeleteChangelistWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152671)

<a id="sym-152798"></a>

## FPerforceDeleteChangelistWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 334 · prototype

```
bool FPerforceDeleteChangelistWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152672)

<a id="sym-152799"></a>

## FPerforceEditChangelistWorker::FPerforceEditChangelistWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 343 · function

```
FPerforceEditChangelistWorker::FPerforceEditChangelistWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 343–345

```
344 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
345 Пустое тело функции.
```

<a id="sym-152800"></a>

## FPerforceEditChangelistWorker::~FPerforceEditChangelistWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 346 · prototype

```
FPerforceEditChangelistWorker::~FPerforceEditChangelistWorker()
```

Явное объявление · строки 346–346

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152801"></a>

## FPerforceEditChangelistWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 349 · prototype

```
FName FPerforceEditChangelistWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152673)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152802"></a>

## FPerforceEditChangelistWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 350 · prototype

```
bool FPerforceEditChangelistWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152674)

<a id="sym-152803"></a>

## FPerforceEditChangelistWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 351 · prototype

```
bool FPerforceEditChangelistWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152675)

<a id="sym-152804"></a>

## FPerforceRevertUnchangedWorker::FPerforceRevertUnchangedWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 361 · function

```
FPerforceRevertUnchangedWorker::FPerforceRevertUnchangedWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 361–363

```
362 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
363 Пустое тело функции.
```

<a id="sym-152805"></a>

## FPerforceRevertUnchangedWorker::~FPerforceRevertUnchangedWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 364 · prototype

```
FPerforceRevertUnchangedWorker::~FPerforceRevertUnchangedWorker()
```

Явное объявление · строки 364–364

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152806"></a>

## FPerforceRevertUnchangedWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 367 · prototype

```
FName FPerforceRevertUnchangedWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152676)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152807"></a>

## FPerforceRevertUnchangedWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 368 · prototype

```
bool FPerforceRevertUnchangedWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152677)

<a id="sym-152808"></a>

## FPerforceRevertUnchangedWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 369 · prototype

```
bool FPerforceRevertUnchangedWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152678)

<a id="sym-152809"></a>

## FPerforceReopenWorker::FPerforceReopenWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 381 · function

```
FPerforceReopenWorker::FPerforceReopenWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 381–383

```
382 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
383 Пустое тело функции.
```

<a id="sym-152810"></a>

## FPerforceReopenWorker::~FPerforceReopenWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 384 · prototype

```
FPerforceReopenWorker::~FPerforceReopenWorker()
```

Явное объявление · строки 384–384

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152811"></a>

## FPerforceReopenWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 387 · prototype

```
FName FPerforceReopenWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152679)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152812"></a>

## FPerforceReopenWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 388 · prototype

```
bool FPerforceReopenWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152680)

<a id="sym-152813"></a>

## FPerforceReopenWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 389 · prototype

```
bool FPerforceReopenWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152681)

<a id="sym-152814"></a>

## FPerforceShelveWorker::FPerforceShelveWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 402 · function

```
FPerforceShelveWorker::FPerforceShelveWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 402–404

```
403 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
404 Пустое тело функции.
```

<a id="sym-152815"></a>

## FPerforceShelveWorker::~FPerforceShelveWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 405 · prototype

```
FPerforceShelveWorker::~FPerforceShelveWorker()
```

Явное объявление · строки 405–405

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152816"></a>

## FPerforceShelveWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 408 · prototype

```
FName FPerforceShelveWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152682)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152817"></a>

## FPerforceShelveWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 409 · prototype

```
bool FPerforceShelveWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152683)

<a id="sym-152818"></a>

## FPerforceShelveWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 410 · prototype

```
bool FPerforceShelveWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152685)

<a id="sym-152819"></a>

## FPerforceDeleteShelveWorker::FPerforceDeleteShelveWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 433 · function

```
FPerforceDeleteShelveWorker::FPerforceDeleteShelveWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 433–435

```
434 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
435 Пустое тело функции.
```

<a id="sym-152820"></a>

## FPerforceDeleteShelveWorker::~FPerforceDeleteShelveWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 436 · prototype

```
FPerforceDeleteShelveWorker::~FPerforceDeleteShelveWorker()
```

Явное объявление · строки 436–436

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152821"></a>

## FPerforceDeleteShelveWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 439 · prototype

```
FName FPerforceDeleteShelveWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152686)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152822"></a>

## FPerforceDeleteShelveWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 440 · prototype

```
bool FPerforceDeleteShelveWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152687)

<a id="sym-152823"></a>

## FPerforceDeleteShelveWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 441 · prototype

```
bool FPerforceDeleteShelveWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152688)

<a id="sym-152824"></a>

## FPerforceUnshelveWorker::FPerforceUnshelveWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 454 · function

```
FPerforceUnshelveWorker::FPerforceUnshelveWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 454–456

```
455 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
456 Пустое тело функции.
```

<a id="sym-152825"></a>

## FPerforceUnshelveWorker::~FPerforceUnshelveWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 457 · prototype

```
FPerforceUnshelveWorker::~FPerforceUnshelveWorker()
```

Явное объявление · строки 457–457

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152826"></a>

## FPerforceUnshelveWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 460 · prototype

```
FName FPerforceUnshelveWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152689)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152827"></a>

## FPerforceUnshelveWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 461 · prototype

```
bool FPerforceUnshelveWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152690)

<a id="sym-152828"></a>

## FPerforceUnshelveWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 462 · prototype

```
bool FPerforceUnshelveWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152691)

<a id="sym-152829"></a>

## FPerforceDownloadFileWorker::FPerforceDownloadFileWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 475 · function

```
FPerforceDownloadFileWorker::FPerforceDownloadFileWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 475–477

```
476 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
477 Пустое тело функции.
```

<a id="sym-152830"></a>

## FPerforceDownloadFileWorker::~FPerforceDownloadFileWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 478 · prototype

```
FPerforceDownloadFileWorker::~FPerforceDownloadFileWorker()
```

Явное объявление · строки 478–478

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152831"></a>

## FPerforceDownloadFileWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 481 · prototype

```
FName FPerforceDownloadFileWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152692)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152832"></a>

## FPerforceDownloadFileWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 482 · prototype

```
bool FPerforceDownloadFileWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152693)

<a id="sym-152833"></a>

## FPerforceDownloadFileWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 483 · prototype

```
bool FPerforceDownloadFileWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152694)

<a id="sym-152834"></a>

## FPerforceRevisionInfoWorker::FPerforceRevisionInfoWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 489 · function

```
FPerforceRevisionInfoWorker::FPerforceRevisionInfoWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 489–491

```
490 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
491 Пустое тело функции.
```

<a id="sym-152835"></a>

## FPerforceRevisionInfoWorker::~FPerforceRevisionInfoWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 492 · prototype

```
FPerforceRevisionInfoWorker::~FPerforceRevisionInfoWorker()
```

Явное объявление · строки 492–492

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152836"></a>

## FPerforceRevisionInfoWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 495 · prototype

```
FName FPerforceRevisionInfoWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152695)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152837"></a>

## FPerforceRevisionInfoWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 496 · prototype

```
bool FPerforceRevisionInfoWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152696)

<a id="sym-152838"></a>

## FPerforceRevisionInfoWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 497 · prototype

```
bool FPerforceRevisionInfoWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152697)

<a id="sym-152839"></a>

## FPerforceCreateWorkspaceWorker::FPerforceCreateWorkspaceWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 503 · function

```
FPerforceCreateWorkspaceWorker::FPerforceCreateWorkspaceWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 503–505

```
504 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
505 Пустое тело функции.
```

<a id="sym-152840"></a>

## FPerforceCreateWorkspaceWorker::~FPerforceCreateWorkspaceWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 506 · prototype

```
FPerforceCreateWorkspaceWorker::~FPerforceCreateWorkspaceWorker()
```

Явное объявление · строки 506–506

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152841"></a>

## FPerforceCreateWorkspaceWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 509 · prototype

```
FName FPerforceCreateWorkspaceWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152698)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152842"></a>

## FPerforceCreateWorkspaceWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 510 · prototype

```
bool FPerforceCreateWorkspaceWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152699)

<a id="sym-152843"></a>

## FPerforceCreateWorkspaceWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 511 · prototype

```
bool FPerforceCreateWorkspaceWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152701)

<a id="sym-152844"></a>

## FPerforceCreateWorkspaceWorker::AddType

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 514 · prototype

```
void FPerforceCreateWorkspaceWorker::AddType(const class FCreateWorkspace & Operation,FStringBuilderBase & ClientDesc)
```

[Разбор связанной реализации](symbols-0153.md#sym-152700)

<a id="sym-152845"></a>

## FPerforceDeleteWorkspaceWorker::FPerforceDeleteWorkspaceWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 520 · function

```
FPerforceDeleteWorkspaceWorker::FPerforceDeleteWorkspaceWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 520–522

```
521 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
522 Пустое тело функции.
```

<a id="sym-152846"></a>

## FPerforceDeleteWorkspaceWorker::~FPerforceDeleteWorkspaceWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 523 · prototype

```
FPerforceDeleteWorkspaceWorker::~FPerforceDeleteWorkspaceWorker()
```

Явное объявление · строки 523–523

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152847"></a>

## FPerforceDeleteWorkspaceWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 526 · prototype

```
FName FPerforceDeleteWorkspaceWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152702)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152848"></a>

## FPerforceDeleteWorkspaceWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 527 · prototype

```
bool FPerforceDeleteWorkspaceWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152703)

<a id="sym-152849"></a>

## FPerforceDeleteWorkspaceWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 528 · prototype

```
bool FPerforceDeleteWorkspaceWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152704)

<a id="sym-152850"></a>

## FPerforceGetChangelistDetailsWorker::FPerforceGetChangelistDetailsWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 534 · function

```
FPerforceGetChangelistDetailsWorker::FPerforceGetChangelistDetailsWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 534–536

```
535 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
536 Пустое тело функции.
```

<a id="sym-152851"></a>

## FPerforceGetChangelistDetailsWorker::~FPerforceGetChangelistDetailsWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 537 · prototype

```
FPerforceGetChangelistDetailsWorker::~FPerforceGetChangelistDetailsWorker()
```

Явное объявление · строки 537–537

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152852"></a>

## FPerforceGetChangelistDetailsWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 540 · prototype

```
FName FPerforceGetChangelistDetailsWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152705)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152853"></a>

## FPerforceGetChangelistDetailsWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 541 · prototype

```
bool FPerforceGetChangelistDetailsWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152706)

<a id="sym-152854"></a>

## FPerforceGetChangelistDetailsWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 542 · prototype

```
bool FPerforceGetChangelistDetailsWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152707)

<a id="sym-152855"></a>

## FPerforceGetFileWorker::FPerforceGetFileWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 548 · function

```
FPerforceGetFileWorker::FPerforceGetFileWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 548–550

```
549 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
550 Пустое тело функции.
```

<a id="sym-152856"></a>

## FPerforceGetFileWorker::~FPerforceGetFileWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 551 · prototype

```
FPerforceGetFileWorker::~FPerforceGetFileWorker()
```

Явное объявление · строки 551–551

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152857"></a>

## FPerforceGetFileWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 554 · prototype

```
FName FPerforceGetFileWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152708)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152858"></a>

## FPerforceGetFileWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 555 · prototype

```
bool FPerforceGetFileWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152709)

<a id="sym-152859"></a>

## FPerforceGetFileWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 556 · prototype

```
bool FPerforceGetFileWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152710)

<a id="sym-152860"></a>

## FPerforceWhereWorker::FPerforceWhereWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 562 · function

```
FPerforceWhereWorker::FPerforceWhereWorker(FPerforceSourceControlProvider & InSourceControlProvider)
```

AST · строки 562–564

```
563 Инициализирует — : IPerforceSourceControlWorker(InSourceControlProvider)
564 Пустое тело функции.
```

<a id="sym-152861"></a>

## FPerforceWhereWorker::~FPerforceWhereWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 565 · prototype

```
FPerforceWhereWorker::~FPerforceWhereWorker()
```

Явное объявление · строки 565–565

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152862"></a>

## FPerforceWhereWorker::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 568 · prototype

```
FName FPerforceWhereWorker::GetName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152711)

Комментарий исходника

```
IPerforceSourceControlWorker interface
```

<a id="sym-152863"></a>

## FPerforceWhereWorker::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 569 · prototype

```
bool FPerforceWhereWorker::Execute(FPerforceSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0153.md#sym-152712)

<a id="sym-152864"></a>

## FPerforceWhereWorker::UpdateStates

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlOperations.h, строка 570 · prototype

```
bool FPerforceWhereWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152713)

<a id="sym-152865"></a>

## __anondd9557870111::ParseCmdLineSetting

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 42 · function

```
void __anondd9557870111::ParseCmdLineSetting(FSourceControlInitSettings & Settings)
```

AST · строки 42–64

```
44 Если (!Settings.ShouldReadFromCmdLine())
46   Завершает вызов без значения
49 Объявляет — auto ParseCmdLineSetting = [&Settings](const TCHAR* SettingKey) -> void { FString SettingValue; if (FParse::Value(FCommandLine::Get(), *WriteToString<64>(SettingKey, TEXT("=")), SettingValue)) { Settings.AddSetting(SettingKey, SettingValue); } };
58 Вызывает ParseCmdLineSetting(TEXT("P4Port"))
59 Вызывает ParseCmdLineSetting(TEXT("P4User"))
60 Вызывает ParseCmdLineSetting(TEXT("P4Client"))
61 Вызывает ParseCmdLineSetting(TEXT("P4Host"))
62 Вызывает ParseCmdLineSetting(TEXT("P4Passwd"))
63 Вызывает ParseCmdLineSetting(TEXT("P4Changelist"))
```

<a id="sym-152866"></a>

## __anondd9557870111::ParseCmdLineSetting::__anondd9557870202

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 50 · function

```
void __anondd9557870111::ParseCmdLineSetting::__anondd9557870202(const TCHAR* SettingKey)
```

Лямбда AST · строки 50–56

```
49 Захват лямбды — [&Settings]
51 Объявляет — FString SettingValue;
52 Если (FParse::Value(FCommandLine::Get(), *WriteToString<64>(SettingKey, TEXT("=")), SettingValue))
54   Вызывает Settings.AddSetting(SettingKey, SettingValue)
```

<a id="sym-152867"></a>

## FPerforceSourceControlProvider::FPerforceSourceControlProvider

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 67 · function

```
FPerforceSourceControlProvider::FPerforceSourceControlProvider()
```

AST · строки 67–79

```
68 Инициализирует — : PerforceSCCSettings(*this, FStringView()) , InitialSettings(FSourceControlInitSettings::EBehavior::OverrideExisting, FSourceControlInitSettings::ECmdLineFlags::ReadAll) , OwnerName(TEXT("Default")) , bServerAvailable(false) , bIsWorkspaceValidForProject(true) , bLoginError(false) , PersistentConnection(nullptr)
76 Вызывает ParseCmdLineSetting(InitialSettings)
78 Вызывает AccessSettings().LoadSettings()
```

<a id="sym-152868"></a>

## FPerforceSourceControlProvider::FPerforceSourceControlProvider

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 81 · function

```
FPerforceSourceControlProvider::FPerforceSourceControlProvider(const FStringView & InOwnerName,const FSourceControlInitSettings & InInitialSettings)
```

AST · строки 81–97

```
82 Инициализирует — : PerforceSCCSettings(*this, InOwnerName) , InitialSettings(InInitialSettings) , OwnerName(InOwnerName) , bServerAvailable(false) , bIsWorkspaceValidForProject(true) , bLoginError(false) , PersistentConnection(nullptr)
91 Вызывает ParseCmdLineSetting(InitialSettings)
93 Вызывает AccessSettings().SetAllowSave(InInitialSettings.CanWriteToConfigFile())
94 Вызывает AccessSettings().SetAllowLoad(InInitialSettings.CanReadFromConfigFile())
96 Вызывает AccessSettings().LoadSettings()
```

<a id="sym-152869"></a>

## FPerforceSourceControlProvider::Init

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 99 · function

```
void FPerforceSourceControlProvider::Init(bool bForceConnection)
```

AST · строки 99–104

```
101 Объявляет — const EInitFlags Flags = bForceConnection ? EInitFlags::AttemptConnection : EInitFlags::None;
103 Вызывает ParseCommandLineSettings(Flags)
```

<a id="sym-152870"></a>

## FPerforceSourceControlProvider::Init

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 106 · function

```
ISourceControlProvider::FInitResult FPerforceSourceControlProvider::Init(EInitFlags Flags)
```

AST · строки 106–112

```
108 Объявляет — FInitResult Result = ParseCommandLineSettings(Flags);
109 Записывает в Result.bIsAvailable значение IsAvailable()
111 Возвращает Result
```

<a id="sym-152871"></a>

## FPerforceSourceControlProvider::Close

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 114 · function

```
void FPerforceSourceControlProvider::Close()
```

AST · строки 114–129

```
116 Если ( PersistentConnection )
118   Вызывает PersistentConnection->Disconnect()
119   Вызывает PersistentConnection.Reset()
124 Объявляет — FWriteScopeLock WriteToStateCacheLock(StateCacheLock);
125 Вызывает StateCache.Empty()
128 Записывает в bServerAvailable значение false
```

<a id="sym-152872"></a>

## FPerforceSourceControlProvider::GetStateInternal

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 131 · function

```
TSharedRef<FPerforceSourceControlState,ESPMode::ThreadSafe> FPerforceSourceControlProvider::GetStateInternal(const FString & Filename)
```

AST · строки 131–153

```
133 Объявляет — TSharedRef<FPerforceSourceControlState, ESPMode::ThreadSafe>* State;
135 Объявляет — FReadScopeLock ReadFromStateCacheLock(StateCacheLock);
136 Записывает в State значение StateCache.Find(Filename)
139 Если (State != NULL)
142   Возвращает (*State)
144 Иначе
146   Объявляет — FWriteScopeLock WriteToStateCacheLock(StateCacheLock);
149   Объявляет — TSharedRef<FPerforceSourceControlState, ESPMode::ThreadSafe> NewState = MakeShared<FPerforceSourceControlState>(Filename);
150   Вызывает StateCache.Add(Filename, NewState)
151   Возвращает NewState
```

<a id="sym-152873"></a>

## FPerforceSourceControlProvider::GetStateInternal

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 155 · function

```
TSharedRef<FPerforceSourceControlChangelistState,ESPMode::ThreadSafe> FPerforceSourceControlProvider::GetStateInternal(const FPerforceSourceControlChangelist & InChangelist)
```

AST · строки 155–177

```
157 Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe>* State;
159 Объявляет — FReadScopeLock ReadFromChangelistsStateCacheLock(ChangelistsStateCacheLock);
160 Записывает в State значение ChangelistsStateCache.Find(InChangelist)
163 Если (State != NULL)
166   Возвращает (*State)
168 Иначе
170   Объявляет — FWriteScopeLock WriteToChangelistsStateCacheLock(ChangelistsStateCacheLock);
173   Объявляет — TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe> NewState = MakeShared<FPerforceSourceControlChangelistState>(InChangelist);
174   Вызывает ChangelistsStateCache.Add(InChangelist, NewState)
175   Возвращает NewState
```

<a id="sym-152874"></a>

## FPerforceSourceControlProvider::GetStatusText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 179 · function

```
FText FPerforceSourceControlProvider::GetStatusText() const
```

AST · строки 179–203

```
181 Объявляет — const FPerforceSourceControlSettings& Settings = AccessSettings();
183 Объявляет — FFormatNamedArguments Args;
184 Вызывает Args.Add( TEXT("IsEnabled"), IsEnabled() ? LOCTEXT("Yes", "Yes") : LOCTEXT("No", "No") )
185 Вызывает Args.Add( TEXT("IsConnected"), (IsEnabled() && IsAvailable()) ? LOCTEXT("Yes", "Yes") : LOCTEXT("No", "No") )
186 Вызывает Args.Add( TEXT("PortNumber"), FText::FromString( Settings.GetPort() ) )
187 Вызывает Args.Add( TEXT("UserName"), FText::FromString( Settings.GetUserName() ) )
188 Вызывает Args.Add( TEXT("ClientSpecName"), FText::FromString( Settings.GetWorkspace() ) )
190 Объявляет — FText FormattedError;
191 Объявляет — TArray<FText> RecentErrors = GetLastErrors();
192 Если (RecentErrors.Num() > 0)
194   Объявляет — FFormatNamedArguments ErrorArgs;
195   Вызывает ErrorArgs.Add( TEXT("ErrorText"), RecentErrors[0] )
197   Записывает в FormattedError значение FText::Format( LOCTEXT("PerforceErrorStatusText", "Error: {ErrorText}\n\n"), ErrorArgs )
200 Вызывает Args.Add( TEXT("ErrorText"), FormattedError)
202 Возвращает FText::Format( LOCTEXT("PerforceStatusText", "{ErrorText}Enabled: {IsEnabled}\nConnected: {IsConnected}\n\nPort: {PortNumber}\nUser name: {UserName}\nClient name: {ClientSpecName}"), Args )
```

<a id="sym-152875"></a>

## FPerforceSourceControlProvider::GetStatus

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 205 · function

```
TMap<ISourceControlProvider::EStatus,FString> FPerforceSourceControlProvider::GetStatus() const
```

AST · строки 205–230

```
207 Объявляет — const FPerforceSourceControlSettings& Settings = AccessSettings();
208 Объявляет — TMap<EStatus, FString> Result;
209 Вызывает Result.Add(EStatus::Enabled, IsEnabled() ? TEXT("Yes") : TEXT("No") )
210 Вызывает Result.Add(EStatus::Connected, (IsEnabled() && IsAvailable()) ? TEXT("Yes") : TEXT("No") )
211 Вызывает Result.Add(EStatus::Port, Settings.GetPort())
212 Вызывает Result.Add(EStatus::User, Settings.GetUserName())
213 Вызывает Result.Add(EStatus::Client, Settings.GetWorkspace())
215 Если (!Settings.GetWorkspace().IsEmpty())
217   Объявляет — FScopedPerforceConnection ScopedConnection(EConcurrency::Synchronous, *const_cast<FPerforceSourceControlProvider*>(this));
218   Если (ScopedConnection.IsValid())
220     Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
221     Вызывает Result.Add(EStatus::WorkspacePath, Connection.ClientRoot)
224 Если (!Settings.GetChangelistNumber().IsEmpty())
226   Вызывает Result.Add(EStatus::Changeset, Settings.GetChangelistNumber())
229 Возвращает Result
```

<a id="sym-152876"></a>

## FPerforceSourceControlProvider::IsEnabled

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 232 · function

```
bool FPerforceSourceControlProvider::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 232–235

```
234 Возвращает true
```

<a id="sym-152877"></a>

## FPerforceSourceControlProvider::IsAvailable

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 237 · function

```
bool FPerforceSourceControlProvider::IsAvailable() const
```

AST · строки 237–240

```
239 Возвращает bServerAvailable && !IsLoginError() && bIsWorkspaceValidForProject
```

<a id="sym-152878"></a>

## FPerforceSourceControlProvider::EstablishPersistentConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 242 · function

```
bool FPerforceSourceControlProvider::EstablishPersistentConnection(FSourceControlResultInfo * OutResultInfo)
```

AST · строки 242–262

```
244 Объявляет — FPerforceConnectionInfo ConnectionInfo = AccessSettings().GetConnectionInfo();
246 Объявляет — bool bIsValidConnection = false;
247 Если (!PersistentConnection)
249   Записывает в PersistentConnection значение MakeUnique<FPerforceConnection>(ConnectionInfo, *this, OutResultInfo)
252 Записывает в bIsValidConnection значение PersistentConnection->IsValidConnection()
253 Если (!bIsValidConnection)
255   Вызывает PersistentConnection.Reset()
256   Записывает в PersistentConnection значение MakeUnique<FPerforceConnection>(ConnectionInfo, *this, OutResultInfo)
257   Записывает в bIsValidConnection значение PersistentConnection->IsValidConnection()
260 Записывает в bServerAvailable значение bIsValidConnection
261 Возвращает bIsValidConnection
```

<a id="sym-152879"></a>

## FPerforceSourceControlProvider::ResetPersistentConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 264 · function

```
void FPerforceSourceControlProvider::ResetPersistentConnection()
```

Передаёт управление PersistentConnection.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает PersistentConnection.Reset()
```

<a id="sym-152880"></a>

## FPerforceSourceControlProvider::ParseCommandLineSettings

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 269 · function

```
ISourceControlProvider::FInitResult FPerforceSourceControlProvider::ParseCommandLineSettings(EInitFlags InitFlags)
```

AST · строки 269–354

```
271 Объявляет — ISourceControlProvider::FInitResult Result;
273 Объявляет — FPerforceSourceControlSettings& P4Settings = AccessSettings();
276 Объявляет — FString PortName = P4Settings.GetPort();
277 Объявляет — FString UserName = P4Settings.GetUserName();
278 Объявляет — FString ClientSpecName = P4Settings.GetWorkspace();
279 Объявляет — FString HostOverrideName = P4Settings.GetHostOverride();
280 Объявляет — FString Changelist = P4Settings.GetChangelistNumber();
282 Объявляет — EConnectionOptions ConnectionOptions = EConnectionOptions::None;
287 Если (InitialSettings.HasOverrides())
289   Вызывает InitialSettings.OverrideSetting(TEXT("P4Port"), PortName)
290   Вызывает InitialSettings.OverrideSetting(TEXT("P4User"), UserName)
291   Вызывает InitialSettings.OverrideSetting(TEXT("P4Client"), ClientSpecName)
292   Вызывает InitialSettings.OverrideSetting(TEXT("P4Host"), HostOverrideName)
293   Вызывает InitialSettings.OverrideSetting(TEXT("P4Passwd"), Ticket)
294   Вызывает InitialSettings.OverrideSetting(TEXT("P4Changelist"), Changelist)
298   Если (InitialSettings.IsOverridden(TEXT("P4Client")))
300     Обновляет ConnectionOptions операцией |= с EConnectionOptions::WorkspaceOptional
303   Вызывает P4Settings.SetPort(PortName)
304   Вызывает P4Settings.SetUserName(UserName)
305   Вызывает P4Settings.SetWorkspace(ClientSpecName)
306   Вызывает P4Settings.SetHostOverride(HostOverrideName)
307   Вызывает P4Settings.SetChangelistNumber(Changelist)
310 Если (EnumHasAnyFlags(InitFlags, EInitFlags::AttemptConnection))
312   Записывает в bLoginError значение false
314   Объявляет — FPerforceConnectionInfo ConnectionInfo = P4Settings.GetConnectionInfo();
315   Объявляет — FPerforceConnectionInfo OutputSettings;
317   Если (EnumHasAnyFlags(InitFlags, EInitFlags::SuppressErrorLogging))
319     Обновляет ConnectionOptions операцией |= с EConnectionOptions::SuppressErrorLogging
322   Если (FPerforceConnection::EnsureValidConnection(ConnectionInfo, *this, ConnectionOptions, OutputSettings, Result.Errors))
325     Вызывает P4Settings.SetPort(OutputSettings.Port)
326     Вызывает P4Settings.SetUserName(OutputSettings.UserName)
327     Вызывает P4Settings.SetWorkspace(OutputSettings.Workspace)
329     Записывает в bServerAvailable значение true
334   Если (!OutputSettings.Port.IsEmpty())
336     Вызывает Result.ConnectionSettings.Add(ISourceControlProvider::EStatus::Port, OutputSettings.Port)
339   Если (!OutputSettings.UserName.IsEmpty())
341     Вызывает Result.ConnectionSettings.Add(ISourceControlProvider::EStatus::User, OutputSettings.UserName)
344   Если (!OutputSettings.Workspace.IsEmpty())
346     Вызывает Result.ConnectionSettings.Add(ISourceControlProvider::EStatus::Client, OutputSettings.Workspace)
351 Вызывает SaveConnectionSettings()
353 Возвращает Result
```

<a id="sym-152881"></a>

## FPerforceSourceControlProvider::GetTicket

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 356 · function

```
const FString & FPerforceSourceControlProvider::GetTicket() const
```

Границы Ctags · строки 356–359

```
358 Возвращает Ticket
```

<a id="sym-152882"></a>

## FPerforceSourceControlProvider::GetOwnerName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 361 · function

```
const FString & FPerforceSourceControlProvider::GetOwnerName() const
```

Границы Ctags · строки 361–364

```
363 Возвращает OwnerName
```

<a id="sym-152883"></a>

## FPerforceSourceControlProvider::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 366 · function

```
const FName & FPerforceSourceControlProvider::GetName() const
```

Границы Ctags · строки 366–369

```
368 Возвращает ProviderName
```

<a id="sym-152884"></a>

## FPerforceSourceControlProvider::SetLastErrors

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 371 · function

```
void FPerforceSourceControlProvider::SetLastErrors(const TArray<FText> & InErrors)
```

AST · строки 371–389

```
373 Объявляет — static FString SessionExpiredMessage(TEXT("Your session has expired, please login again.\n"));
375 Объявляет — bool bContainsLoginError = false;
376 Перебор — for (const FText& It : InErrors)
378   Если (It.ToString() == SessionExpiredMessage)
380     Записывает в bContainsLoginError значение true
381     Выходит из ближайшего цикла или switch — break;
385 Записывает в bLoginError значение bContainsLoginError
387 Объявляет — FScopeLock Lock(&LastErrorsCriticalSection);
388 Записывает в LastErrors значение InErrors
```

<a id="sym-152885"></a>

## FPerforceSourceControlProvider::IsLoginError

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 391 · function

```
bool FPerforceSourceControlProvider::IsLoginError() const
```

AST · строки 391–394

```
393 Возвращает bLoginError
```

<a id="sym-152886"></a>

## FPerforceSourceControlProvider::SetIsWorkspaceValidForProject

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 396 · function

```
void FPerforceSourceControlProvider::SetIsWorkspaceValidForProject(const bool bInIsWorkspaceValidForProject)
```

Выполняет присваивание bIsWorkspaceValidForProject из bInIsWorkspaceValidForProject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 396–399

```
398 Записывает в bIsWorkspaceValidForProject значение bInIsWorkspaceValidForProject
```

<a id="sym-152887"></a>

## FPerforceSourceControlProvider::GetLastErrors

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 401 · function

```
TArray<FText> FPerforceSourceControlProvider::GetLastErrors() const
```

AST · строки 401–406

```
403 Объявляет — FScopeLock Lock(&LastErrorsCriticalSection);
404 Объявляет — TArray<FText> Result = LastErrors;
405 Возвращает Result
```

<a id="sym-152888"></a>

## FPerforceSourceControlProvider::GetNumLastErrors

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 408 · function

```
int32 FPerforceSourceControlProvider::GetNumLastErrors() const
```

AST · строки 408–412

```
410 Объявляет — FScopeLock Lock(&LastErrorsCriticalSection);
411 Возвращает LastErrors.Num()
```

<a id="sym-152889"></a>

## FPerforceSourceControlProvider::GetState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 414 · function

```
ECommandResult::Type FPerforceSourceControlProvider::GetState(const TArray<FString> & InFiles,TArray<TSharedRef<ISourceControlState,ESPMode::ThreadSafe>> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 414–434

```
416 Если (!IsEnabled())
418   Возвращает ECommandResult::Failed
421 Объявляет — TArray<FString> AbsoluteFiles = SourceControlHelpers::AbsoluteFilenames(InFiles);
423 Если (InStateCacheUsage == EStateCacheUsage::ForceUpdate)
425   Вызывает Execute(ISourceControlOperation::Create<FUpdateStatus>(), AbsoluteFiles)
428 Цикл — for( TArray<FString>::TConstIterator It(AbsoluteFiles); It; It++)
430   Вызывает OutState.Add(GetStateInternal(*It))
433 Возвращает ECommandResult::Succeeded
```

<a id="sym-152890"></a>

## FPerforceSourceControlProvider::GetState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 436 · function

```
ECommandResult::Type FPerforceSourceControlProvider::GetState(const TArray<FSourceControlChangelistRef> & InChangelists,TArray<FSourceControlChangelistStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 436–458

```
438 Если (!IsEnabled())
440   Возвращает ECommandResult::Failed
443 Если (InStateCacheUsage == EStateCacheUsage::ForceUpdate)
445   Объявляет — TSharedRef<class FUpdatePendingChangelistsStatus, ESPMode::ThreadSafe> UpdatePendingChangelistsOperation = ISourceControlOperation::Create<FUpdatePendingChangelistsStatus>();
446   Вызывает UpdatePendingChangelistsOperation->SetChangelistsToUpdate(InChangelists)
448   Вызывает ISourceControlProvider::Execute(UpdatePendingChangelistsOperation, EConcurrency::Synchronous)
451 Перебор — for (FSourceControlChangelistRef Changelist : InChangelists)
453   Объявляет — FPerforceSourceControlChangelistRef PerforceChangelist = StaticCastSharedRef<FPerforceSourceControlChangelist>(Changelist);
454   Вызывает OutState.Add(GetStateInternal(PerforceChangelist.Get()))
457 Возвращает ECommandResult::Succeeded
```

<a id="sym-152891"></a>

## FPerforceSourceControlProvider::RemoveFileFromCache

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 460 · function

```
bool FPerforceSourceControlProvider::RemoveFileFromCache(const FString & Filename)
```

AST · строки 460–464

```
462 Объявляет — FWriteScopeLock WriteToStateCacheLock(StateCacheLock);
463 Возвращает StateCache.Remove(Filename) > 0
```

<a id="sym-152892"></a>

## FPerforceSourceControlProvider::RemoveChangelistFromCache

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 466 · function

```
bool FPerforceSourceControlProvider::RemoveChangelistFromCache(const FPerforceSourceControlChangelist & Changelist)
```

AST · строки 466–470

```
468 Объявляет — FWriteScopeLock WriteToChangelistsStateCacheLock(ChangelistsStateCacheLock);
469 Возвращает ChangelistsStateCache.Remove(Changelist) > 0
```

<a id="sym-152893"></a>

## FPerforceSourceControlProvider::GetCachedStateByPredicate

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 472 · function

```
TArray<FSourceControlStateRef> FPerforceSourceControlProvider::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlStateRef &)> Predicate) const
```

AST · строки 472–486

```
474 Объявляет — FReadScopeLock ReadFromStateCacheLock(StateCacheLock);
476 Объявляет — TArray<FSourceControlStateRef> Result;
477 Перебор — for (const auto& CacheItem : StateCache)
479   Объявляет — FSourceControlStateRef State = CacheItem.Value;
480   Если (Predicate(State))
482     Вызывает Result.Add(State)
485 Возвращает Result
```

<a id="sym-152894"></a>

## FPerforceSourceControlProvider::GetCachedStateByPredicate

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 488 · function

```
TArray<FSourceControlChangelistStateRef> FPerforceSourceControlProvider::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlChangelistStateRef &)> Predicate) const
```

AST · строки 488–502

```
490 Объявляет — FReadScopeLock ReadFromChangelistsStateCacheLock(ChangelistsStateCacheLock);
492 Объявляет — TArray<FSourceControlChangelistStateRef> Result;
493 Перебор — for (const auto& CacheItem : ChangelistsStateCache)
495   Объявляет — FSourceControlChangelistStateRef State = CacheItem.Value;
496   Если (Predicate(State))
498     Вызывает Result.Add(State)
501 Возвращает Result
```

<a id="sym-152895"></a>

## FPerforceSourceControlProvider::RegisterSourceControlStateChanged_Handle

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 504 · function

```
FDelegateHandle FPerforceSourceControlProvider::RegisterSourceControlStateChanged_Handle(const FSourceControlStateChanged::FDelegate & SourceControlStateChanged)
```

Возвращает результат OnSourceControlStateChanged.Add с аргументами  SourceControlStateChanged . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает OnSourceControlStateChanged.Add( SourceControlStateChanged )
```

<a id="sym-152896"></a>

## FPerforceSourceControlProvider::UnregisterSourceControlStateChanged_Handle

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 509 · function

```
void FPerforceSourceControlProvider::UnregisterSourceControlStateChanged_Handle(FDelegateHandle Handle)
```

Передаёт управление OnSourceControlStateChanged.Remove с аргументами  Handle . Сам вызов записан как отдельная инструкция.

AST · строки 509–512

```
511 Вызывает OnSourceControlStateChanged.Remove( Handle )
```

<a id="sym-152897"></a>

## FPerforceSourceControlProvider::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 514 · function

```
ECommandResult::Type FPerforceSourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InBaseChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 514–569

```
516 Если (!IsEnabled())
519   Вызывает InOperationCompleteDelegate.ExecuteIfBound(InOperation, ECommandResult::Failed)
520   Возвращает ECommandResult::Failed
523 Объявляет — TSharedPtr<FPerforceSourceControlChangelist, ESPMode::ThreadSafe> InChangelist = StaticCastSharedPtr<FPerforceSourceControlChangelist>(InBaseChangelist);
525 Объявляет — TArray<FString> AbsoluteFiles = SourceControlHelpers::AbsoluteFilenames(InFiles);
528 Объявляет — TSharedPtr<IPerforceSourceControlWorker, ESPMode::ThreadSafe> Worker = CreateWorker(InOperation->GetName());
529 Если (!Worker.IsValid())
532   Объявляет — FFormatNamedArguments Arguments;
533   Вызывает Arguments.Add( TEXT("OperationName"), FText::FromName(InOperation->GetName()) )
534   Вызывает Arguments.Add( TEXT("ProviderName"), FText::FromName(GetName()) )
535   Объявляет — FText Message = FText::Format(LOCTEXT("UnsupportedOperation", "Operation '{OperationName}' not supported by revision control provider '{ProviderName}'"), Arguments);
537   Вызывает FMessageLog("SourceControl").Error(Message)
538   Вызывает InOperation->AddErrorMessge(Message)
540   Вызывает InOperationCompleteDelegate.ExecuteIfBound(InOperation, ECommandResult::Failed)
541   Возвращает ECommandResult::Failed
544 Объявляет — FPerforceSourceControlChangelist Changelist = InChangelist ? InChangelist.ToSharedRef().Get() : FPerforceSourceControlChangelist();
547 Если (InConcurrency == EConcurrency::Synchronous)
549   Объявляет — FPerforceSourceControlCommand* Command = new FPerforceSourceControlCommand(InOperation, Worker.ToSharedRef());
550   Записывает в Command->bAutoDelete значение false
551   Записывает в Command->Files значение AbsoluteFiles
552   Записывает в Command->StatusBranchNames значение StatusBranchNames
553   Записывает в Command->ContentRoots значение ContentRoots
554   Записывает в Command->OperationCompleteDelegate значение InOperationCompleteDelegate
555   Записывает в Command->Changelist значение Changelist
556   Возвращает ExecuteSynchronousCommand(*Command, InOperation->GetInProgressString(), true)
558 Иначе
560   Объявляет — FPerforceSourceControlCommand* Command = new FPerforceSourceControlCommand(InOperation, Worker.ToSharedRef());
561   Записывает в Command->bAutoDelete значение true
562   Записывает в Command->Files значение AbsoluteFiles
563   Записывает в Command->StatusBranchNames значение StatusBranchNames
564   Записывает в Command->ContentRoots значение ContentRoots
565   Записывает в Command->OperationCompleteDelegate значение InOperationCompleteDelegate
566   Записывает в Command->Changelist значение Changelist
567   Возвращает IssueCommand(*Command, false)
```

<a id="sym-152898"></a>

## FPerforceSourceControlProvider::CanExecuteOperation

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 571 · function

```
bool FPerforceSourceControlProvider::CanExecuteOperation(const FSourceControlOperationRef & InOperation) const
```

AST · строки 571–575

```
573 Объявляет — FPerforceSourceControlProvider* NonConstThis = const_cast<FPerforceSourceControlProvider*>(this);
574 Возвращает IPerforceSourceControlWorker::CreateWorker(InOperation->GetName(), *NonConstThis).IsValid()
```

<a id="sym-152899"></a>

## FPerforceSourceControlProvider::CanCancelOperation

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 577 · function

```
bool FPerforceSourceControlProvider::CanCancelOperation(const FSourceControlOperationRef & InOperation) const
```

AST · строки 577–591

```
579 Цикл — for (int32 CommandIndex = 0; CommandIndex < CommandQueue.Num(); ++CommandIndex)
581   Объявляет — FPerforceSourceControlCommand& Command = *CommandQueue[CommandIndex];
582   Если (Command.Operation == InOperation)
584     Вызывает check(Command.bAutoDelete)
585     Возвращает true
590 Возвращает false
```

<a id="sym-152900"></a>

## FPerforceSourceControlProvider::CancelOperation

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 593 · function

```
void FPerforceSourceControlProvider::CancelOperation(const FSourceControlOperationRef & InOperation)
```

AST · строки 593–605

```
595 Цикл — for (int32 CommandIndex = 0; CommandIndex < CommandQueue.Num(); ++CommandIndex)
597   Объявляет — FPerforceSourceControlCommand& Command = *CommandQueue[CommandIndex];
598   Если (Command.Operation == InOperation)
600     Вызывает check(Command.bAutoDelete)
601     Вызывает Command.Cancel()
602     Завершает вызов без значения
```

<a id="sym-152901"></a>

## FPerforceSourceControlProvider::UsesLocalReadOnlyState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 607 · function

```
bool FPerforceSourceControlProvider::UsesLocalReadOnlyState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 607–610

```
609 Возвращает true
```

<a id="sym-152902"></a>

## FPerforceSourceControlProvider::UsesChangelists

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 612 · function

```
bool FPerforceSourceControlProvider::UsesChangelists() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 612–615

```
614 Возвращает true
```

<a id="sym-152903"></a>

## FPerforceSourceControlProvider::UsesUncontrolledChangelists

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 617 · function

```
bool FPerforceSourceControlProvider::UsesUncontrolledChangelists() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 617–620

```
619 Возвращает true
```

<a id="sym-152904"></a>

## FPerforceSourceControlProvider::UsesCheckout

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 622 · function

```
bool FPerforceSourceControlProvider::UsesCheckout() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 622–625

```
624 Возвращает true
```

<a id="sym-152905"></a>

## FPerforceSourceControlProvider::UsesFileRevisions

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 627 · function

```
bool FPerforceSourceControlProvider::UsesFileRevisions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 627–630

```
629 Возвращает true
```

<a id="sym-152906"></a>

## FPerforceSourceControlProvider::UsesSnapshots

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 632 · function

```
bool FPerforceSourceControlProvider::UsesSnapshots() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 632–635

```
634 Возвращает false
```

<a id="sym-152907"></a>

## FPerforceSourceControlProvider::UsesSoftRevertOnDelete

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 637 · function

```
bool FPerforceSourceControlProvider::UsesSoftRevertOnDelete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 637–640

```
639 Возвращает false
```

<a id="sym-152908"></a>

## FPerforceSourceControlProvider::AllowsDiffAgainstDepot

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 642 · function

```
bool FPerforceSourceControlProvider::AllowsDiffAgainstDepot() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 642–645

```
644 Возвращает true
```

<a id="sym-152909"></a>

## FPerforceSourceControlProvider::HasChangesToSync

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 647 · function

```
TOptional<bool> FPerforceSourceControlProvider::HasChangesToSync() const
```

AST · строки 647–650

```
649 Возвращает TOptional<bool>()
```

<a id="sym-152910"></a>

## FPerforceSourceControlProvider::HasChangesToCheckIn

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 652 · function

```
TOptional<bool> FPerforceSourceControlProvider::HasChangesToCheckIn() const
```

AST · строки 652–655

```
654 Возвращает TOptional<bool>()
```

<a id="sym-152911"></a>

## FPerforceSourceControlProvider::OutputCommandMessages

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 657 · function

```
void FPerforceSourceControlProvider::OutputCommandMessages(const FPerforceSourceControlCommand & InCommand) const
```

AST · строки 657–698

```
659 Если (IsInGameThread())
661   Объявляет — FMessageLog SourceControlLog("SourceControl");
663   Если (InCommand.Operation->ShouldLogErrors())
665     Цикл — for (int32 ErrorIndex = 0; ErrorIndex < InCommand.ResultInfo.ErrorMessages.Num(); ++ErrorIndex)
667       Вызывает SourceControlLog.Error(FText::Format(LOCTEXT("OutputCommandMessagesFormatError", "CommandMessage Command: {0}, Error: {1}"), FText::FromName(InCommand.Operation->GetName()), InCommand.ResultInfo.ErrorMessages[ErrorIndex]))
671   Если (InCommand.Operation->ShouldLogInfos())
673     Цикл — for (int32 InfoIndex = 0; InfoIndex < InCommand.ResultInfo.InfoMessages.Num(); ++InfoIndex)
675       Вызывает SourceControlLog.Info(FText::Format( LOCTEXT("OutputCommandMessagesFormatInfo", "CommandMessage Command: {0}, Info: {1}"), FText::FromName(InCommand.Operation->GetName()), InCommand.ResultInfo.InfoMessages[InfoIndex] ))
683 Иначе
685   Если (InCommand.Operation->ShouldLogErrors())
687     Перебор — for (const FText& Error : InCommand.ResultInfo.ErrorMessages)
689       Вызывает UE_LOGF(LogSourceControl, Error, "Command: %ls, Error: %ls", *InCommand.Operation->GetName().ToString(), *Error.ToString())
693   Перебор — for (const FText& Info : InCommand.ResultInfo.InfoMessages)
695     Вызывает UE_LOGF(LogSourceControl, Log, "Command: %ls, Info: %ls", *InCommand.Operation->GetName().ToString(), *Info.ToString())
```

<a id="sym-152912"></a>

## FPerforceSourceControlProvider::Tick

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 700 · function

```
void FPerforceSourceControlProvider::Tick()
```

AST · строки 700–778

```
702 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceSourceControlProvider::Tick)
704 Объявляет — bool bStatesUpdated = false;
705 Цикл — for (int32 CommandIndex = 0; CommandIndex < CommandQueue.Num(); ++CommandIndex)
707   Объявляет — FPerforceSourceControlCommand& Command = *CommandQueue[CommandIndex];
708   Если (Command.bExecuteProcessed)
711     Вызывает CommandQueue.RemoveAt(CommandIndex)
714     Записывает в bServerAvailable значение Command.bConnectionWasSuccessful && (!Command.bConnectionDropped || Command.bCancelled)
717     Обновляет bStatesUpdated операцией |= с Command.Worker->UpdateStates()
720     Вызывает OutputCommandMessages(Command)
724     Если (!Command.bCancelledWhileTryingToConnect)
726       Вызывает Command.ReturnResults()
730     Если (Command.bAutoDelete)
733       Операция — delete &Command
738     Выходит из ближайшего цикла или switch — break;
741   Иначе
741     Если (Command.bCancelled && !Command.bConnectionWasSuccessful)
744       Вызывает Command.CancelWhileTryingToConnect()
748       Записывает в Command.bAutoDelete значение true
750       Вызывает Command.ReturnResults()
751       Выходит из ближайшего цикла или switch — break;
755 Если (bStatesUpdated)
757   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceSourceControlProvider::Tick::BroadcastStateUpdate)
758   Вызывает OnSourceControlStateChanged.Broadcast()
763 Если (PersistentConnection && !IsRunningCommandlet())
765   Объявляет — const double Now = FPlatformTime::Seconds();
767   Объявляет — const double ElapsedSinceLastComm = Now - PersistentConnection->GetLatestCommuncationTime();
769   Если (ElapsedSinceLastComm > IdleConnectionDisconnectSeconds)
771     Вызывает UE_LOGF(LogSourceControl, Display, "Persistent perforce connection has not been used in %0.f seconds. Dropping connection", ElapsedSinceLastComm)
775     Вызывает Close()
```

<a id="sym-152913"></a>

## ParseGetLabelsResults

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 780 · function

```
void ParseGetLabelsResults(FPerforceSourceControlProvider & InSourceControlProvider,const FP4RecordSet & InRecords,TArray<TSharedRef<ISourceControlLabel>> & OutLabels)
```

AST · строки 780–791

```
783 Перебор — for (const FP4Record& ClientRecord : InRecords)
785   Объявляет — const FString& LabelName = ClientRecord(TEXT("label"));
786   Если (LabelName.Len() > 0)
788     Вызывает OutLabels.Add(MakeShared<FPerforceSourceControlLabel>(InSourceControlProvider, LabelName))
```

<a id="sym-152914"></a>

## FPerforceSourceControlProvider::GetLabels

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 793 · function

```
TArray<TSharedRef<ISourceControlLabel>> FPerforceSourceControlProvider::GetLabels(const FString & InMatchingSpec) const
```

AST · строки 793–823

```
795 Объявляет — TArray< TSharedRef<ISourceControlLabel> > Labels;
798 Объявляет — FScopedPerforceConnection ScopedConnection(EConcurrency::Synchronous, *const_cast<FPerforceSourceControlProvider*>(this));
799 Если (ScopedConnection.IsValid())
801   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
802   Объявляет — FP4RecordSet Records;
803   Объявляет — TArray<FString> Parameters;
804   Объявляет — FSourceControlResultInfo ResultInfo;
805   Вызывает Parameters.Add(TEXT("-E"))
806   Вызывает Parameters.Add(InMatchingSpec)
807   Объявляет — bool bConnectionDropped = false;
808   Если (Connection.RunCommand(TEXT("labels"), Parameters, Records, ResultInfo, FOnIsCancelled(), bConnectionDropped))
811     Вызывает ParseGetLabelsResults(*const_cast<FPerforceSourceControlProvider*>(this), Records, Labels)
813   Иначе
815     Перебор — for (const FText& ErrorMsg : ResultInfo.ErrorMessages)
817       Вызывает FMessageLog("SourceControl").Warning(FText::Format(LOCTEXT("GetLabelsErrorFormat", "GetLabels Warning: {0}"), ErrorMsg))
822 Возвращает Labels
```

<a id="sym-152915"></a>

## FPerforceSourceControlProvider::GetChangelists

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 825 · function

```
TArray<FSourceControlChangelistRef> FPerforceSourceControlProvider::GetChangelists(EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 825–857

```
827 Если (!IsEnabled())
829   Возвращает TArray<FSourceControlChangelistRef>()
832 Если (InStateCacheUsage == EStateCacheUsage::ForceUpdate)
834   Объявляет — TSharedRef<class FUpdatePendingChangelistsStatus, ESPMode::ThreadSafe> UpdatePendingChangelistsOperation = ISourceControlOperation::Create<FUpdatePendingChangelistsStatus>();
835   Вызывает UpdatePendingChangelistsOperation->SetUpdateAllChangelists(true)
837   Вызывает ISourceControlProvider::Execute(UpdatePendingChangelistsOperation, EConcurrency::Synchronous)
840 Объявляет — TArray<FSourceControlChangelistRef> Changelists;
842 Объявляет — FReadScopeLock ReadFromChangelistsStateCacheLock(ChangelistsStateCacheLock);
843 Вызывает Algo::Transform(ChangelistsStateCache, Changelists, [](const TPair<FPerforceSourceControlChangelist, TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe>>& Pair) { return MakeShared<FPerforceSourceControlChangelist, ESPMode::ThreadSafe>(Pair.Key); })
851 Вызывает Changelists.Sort([](const FSourceControlChangelistRef& Lhs, const FSourceControlChangelistRef& Rhs) { return static_cast<const FPerforceSourceControlChangelist&>(Lhs.Get()).ToInt() < static_cast<const FPerforceSourceControlChangelist&>(Rhs.Get()).ToInt(); })
856 Возвращает Changelists
```

<a id="sym-152916"></a>

## FPerforceSourceControlProvider::GetChangelists::__anondd9557870302

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 844 · function

```
FPerforceSourceControlProvider::GetChangelists::__anondd9557870302(const TPair<FPerforceSourceControlChangelist, TSharedRef<FPerforceSourceControlChangelistState, ESPMode::ThreadSafe>>& Pair)
```

Лямбда AST · строки 844–846

```
843 Захват лямбды — []
845 Возвращает MakeShared<FPerforceSourceControlChangelist, ESPMode::ThreadSafe>(Pair.Key)
```

<a id="sym-152917"></a>

## FPerforceSourceControlProvider::GetChangelists::__anondd9557870402

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 852 · function

```
FPerforceSourceControlProvider::GetChangelists::__anondd9557870402(const FSourceControlChangelistRef& Lhs, const FSourceControlChangelistRef& Rhs)
```

Лямбда AST · строки 852–854

```
851 Захват лямбды — []
853 Возвращает static_cast<const FPerforceSourceControlChangelist&>(Lhs.Get()).ToInt() < static_cast<const FPerforceSourceControlChangelist&>(Rhs.Get()).ToInt()
```

<a id="sym-152918"></a>

## FPerforceSourceControlProvider::TryToDownloadFileFromBackgroundThread

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 859 · function

```
bool FPerforceSourceControlProvider::TryToDownloadFileFromBackgroundThread(const TSharedRef<class FDownloadFile> & InOperation,const TArray<FString> & InFiles)
```

AST · строки 859–917

```
861 Если (!IsEnabled())
863   Возвращает false
866 Объявляет — TSharedPtr<IPerforceSourceControlWorker, ESPMode::ThreadSafe> Worker = CreateWorker(InOperation->GetName());
867 Если (!Worker.IsValid())
870   Объявляет — FFormatNamedArguments Arguments;
871   Вызывает Arguments.Add(TEXT("OperationName"), FText::FromName(InOperation->GetName()))
872   Вызывает Arguments.Add(TEXT("ProviderName"), FText::FromName(GetName()))
873   Объявляет — FText Message = FText::Format(LOCTEXT("UnsupportedOperation", "Operation '{OperationName}' not supported by revision control provider '{ProviderName}'"), Arguments);
875   Вызывает InOperation->AddErrorMessge(Message)
877   Возвращает false
886 Объявляет — FPerforceSourceControlCommand Command(InOperation, Worker.ToSharedRef());
887 Записывает в Command.bAutoDelete значение false
888 Записывает в Command.Files значение SourceControlHelpers::AbsoluteFilenames(InFiles)
889 Записывает в Command.StatusBranchNames значение StatusBranchNames
890 Записывает в Command.ContentRoots значение ContentRoots
894 Вызывает Command.DoThreadedWork()
897 Вызывает check(Command.Worker->UpdateStates() == false)
899 Если (!Command.bConnectionWasSuccessful && !Command.bCancelled)
901   Вызывает Command.ResultInfo.OnConnectionFailed()
904 Иначе
904   Если (Command.bConnectionDropped)
906     Вызывает Command.ResultInfo.OnConnectionDroped()
909 Вызывает OutputCommandMessages(Command)
911 Если (!Command.bCancelledWhileTryingToConnect)
913   Вызывает Command.ReturnResults()
916 Возвращает Command.bCommandSuccessful
```

<a id="sym-152919"></a>

## FPerforceSourceControlProvider::SwitchWorkspace

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 919 · function

```
ECommandResult::Type FPerforceSourceControlProvider::SwitchWorkspace(FStringView NewWorkspaceName,FSourceControlResultInfo & OutResultInfo,FString * OutOldWorkspaceName)
```

AST · строки 919–990

```
921 Если (!CommandQueue.IsEmpty())
923   Вызывает UE_LOGF(LogSourceControl, Log, "Waiting on pending commands before switching workspace")
926   Цикл с условием — while (!CommandQueue.IsEmpty())
929     Вызывает Tick()
932     Вызывает FPlatformProcess::Sleep(0.01f)
937 Вызывает Close()
942 Объявляет — FPerforceSourceControlSettings& P4Settings = AccessSettings();
944 Объявляет — const FString OldWorkspaceName = P4Settings.GetWorkspace();
945 Объявляет — FString WorkspaceName = FString(NewWorkspaceName);
947 Если (!NewWorkspaceName.IsEmpty())
949   Объявляет — FPerforceConnectionInfo NewWorkspaceSettings = P4Settings.GetConnectionInfo();
950   Записывает в NewWorkspaceSettings.Workspace значение WorkspaceName
952   Объявляет — ISourceControlProvider::FInitResult Results;
954   Объявляет — FPerforceConnectionInfo OutputSettings;
955   Если (FPerforceConnection::EnsureValidConnection(NewWorkspaceSettings, *this, EConnectionOptions::WorkspaceOptional, OutputSettings, Results.Errors))
957     Вызывает P4Settings.SetPort(OutputSettings.Port)
958     Вызывает P4Settings.SetUserName(OutputSettings.UserName)
959     Вызывает P4Settings.SetWorkspace(OutputSettings.Workspace)
961     Записывает в bServerAvailable значение true
963     Если (OutOldWorkspaceName != nullptr)
965       Записывает в *OutOldWorkspaceName значение OldWorkspaceName
968   Иначе
970     Объявляет — FText Message = FText::Format(LOCTEXT("Perforce_ConnectionFailed", "Failed to re-establish the connection after switching to workspace {0}"), FText::FromString(FString(NewWorkspaceName)));
972     Вызывает OutResultInfo.ErrorMessages.Add(Message)
975     Вызывает P4Settings.SetWorkspace(OldWorkspaceName)
977     Возвращает ECommandResult::Failed
980 Иначе
984   Вызывает P4Settings.SetWorkspace(WorkspaceName)
987 Вызывает UE_LOGF(LogSourceControl, Log, "Switched workspaces from '%ls' to '%ls'", *OldWorkspaceName, *WorkspaceName)
989 Возвращает ECommandResult::Succeeded
```

<a id="sym-152920"></a>

## FPerforceSourceControlProvider::MakeSettingsWidget

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 993 · function

```
TSharedRef<class SWidget> FPerforceSourceControlProvider::MakeSettingsWidget() const
```

AST · строки 993–998

```
997 Возвращает SNew(SPerforceSourceControlSettings, const_cast<FPerforceSourceControlProvider*>(this))
```

<a id="sym-152921"></a>

## FPerforceSourceControlProvider::Create

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 1001 · function

```
TUniquePtr<ISourceControlProvider> FPerforceSourceControlProvider::Create(const FStringView & InOwnerName,const FSourceControlInitSettings & InInitialSettings) const
```

AST · строки 1001–1004

```
1003 Возвращает MakeUnique<FPerforceSourceControlProvider>(InOwnerName, InInitialSettings)
```

<a id="sym-152922"></a>

## FPerforceSourceControlProvider::AccessSettings

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 1006 · function

```
const FPerforceSourceControlSettings & FPerforceSourceControlProvider::AccessSettings() const
```

Границы Ctags · строки 1006–1009

```
1008 Возвращает PerforceSCCSettings
```

<a id="sym-152923"></a>

## FPerforceSourceControlProvider::AccessSettings

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 1011 · function

```
FPerforceSourceControlSettings & FPerforceSourceControlProvider::AccessSettings()
```

Границы Ctags · строки 1011–1014

```
1013 Возвращает PerforceSCCSettings
```

<a id="sym-152924"></a>

## FPerforceSourceControlProvider::SaveConnectionSettings

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 1016 · function

```
void FPerforceSourceControlProvider::SaveConnectionSettings()
```

Передаёт управление PerforceSCCSettings.SaveSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1016–1019

```
1018 Вызывает PerforceSCCSettings.SaveSettings()
```

<a id="sym-152925"></a>

## FPerforceSourceControlProvider::CreateWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 1021 · function

```
TSharedPtr<IPerforceSourceControlWorker,ESPMode::ThreadSafe> FPerforceSourceControlProvider::CreateWorker(const FName & InOperationName)
```

Возвращает результат IPerforceSourceControlWorker::CreateWorker с аргументами InOperationName, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1021–1024

```
1023 Возвращает IPerforceSourceControlWorker::CreateWorker(InOperationName, *this)
```

<a id="sym-152926"></a>

## FPerforceSourceControlProvider::ExecuteSynchronousCommand

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 1026 · function

```
ECommandResult::Type FPerforceSourceControlProvider::ExecuteSynchronousCommand(FPerforceSourceControlCommand & InCommand,const FText & Task,bool bSuppressResponseMsg)
```

AST · строки 1026–1085

```
1028 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPerforceSourceControlProvider::ExecuteSynchronousCommand)
1030 Объявляет — ECommandResult::Type Result = ECommandResult::Failed;
1032 Операция — struct Local { static void CancelCommand(FPerforceSourceControlCommand* InControlCommand) { InControlCommand->Cancel(); } }
1040 Объявляет — FText TaskText = Task;
1042 Если (bSuppressResponseMsg)
1044   Записывает в TaskText значение FText::GetEmpty()
1046 Объявляет — FScopedSourceControlProgress Progress(TaskText, FSimpleDelegate::CreateStatic(&Local::CancelCommand, &InCommand));
1049 Вызывает IssueCommand( InCommand, false )
1052 Цикл с условием — while (!InCommand.bCancelledWhileTryingToConnect && CommandQueue.Contains(&InCommand))
1055   Вызывает Tick()
1057   Вызывает Progress.Tick()
1060   Вызывает FPlatformProcess::Sleep(0.01f)
1063 Если (InCommand.bCancelled)
1065   Записывает в Result значение ECommandResult::Cancelled
1067 Иначе
1067   Если (InCommand.bCommandSuccessful)
1069     Записывает в Result значение ECommandResult::Succeeded
1073 Если (!InCommand.bCancelled && Result != ECommandResult::Succeeded && !bSuppressResponseMsg)
1075   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("Perforce_ServerUnresponsive", "Perforce server is unresponsive. Please check your connection and try again."))
1079 Если (!InCommand.bAutoDelete)
1081   Операция — delete &InCommand
1084 Возвращает Result
```

<a id="sym-152927"></a>

## FPerforceSourceControlProvider::ExecuteSynchronousCommand::Local::CancelCommand

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 1034 · function

```
void FPerforceSourceControlProvider::ExecuteSynchronousCommand::Local::CancelCommand(FPerforceSourceControlCommand * InControlCommand)
```

Передаёт управление InControlCommand->Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1034–1037

```
1036 Вызывает InControlCommand->Cancel()
```

<a id="sym-152928"></a>

## FPerforceSourceControlProvider::IssueCommand

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 1087 · function

```
ECommandResult::Type FPerforceSourceControlProvider::IssueCommand(FPerforceSourceControlCommand & InCommand,const bool bSynchronous)
```

AST · строки 1087–1107

```
1089 Если ( !bSynchronous && GThreadPool != NULL )
1093   Вызывает GThreadPool->AddQueuedWork(&InCommand)
1094   Вызывает CommandQueue.Add(&InCommand)
1095   Возвращает ECommandResult::Succeeded
1097 Иначе
1099   Записывает в InCommand.bCommandSuccessful значение InCommand.DoWork()
1101   Вызывает InCommand.Worker->UpdateStates()
1103   Вызывает OutputCommandMessages(InCommand)
1105   Возвращает InCommand.ReturnResults()
```

<a id="sym-152929"></a>

## FPerforceSourceControlProvider::QueryStateBranchConfig

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 1109 · function

```
bool FPerforceSourceControlProvider::QueryStateBranchConfig(const FString & ConfigSrc,const FString & ConfigDest)
```

AST · строки 1109–1159

```
1112 Если (ConfigSrc.Len() == 0 || ConfigDest.Len() == 0)
1114   Возвращает false
1118 Объявляет — FScopedPerforceConnection ScopedConnection(EConcurrency::Synchronous, *this);
1119 Если (ScopedConnection.IsValid())
1121   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
1122   Объявляет — FP4RecordSet Records;
1123   Объявляет — TArray<FString> Parameters;
1124   Объявляет — FSourceControlResultInfo ResultInfo;
1125   Вызывает Parameters.Add(TEXT("-o"))
1126   Вызывает Parameters.Add(*ConfigDest)
1127   Вызывает Parameters.Add(*ConfigSrc)
1129   Объявляет — FText GeneralErrorMessage = LOCTEXT("StatusBranchConfigGeneralFailure", "Unable to retrieve status branch configuration from depot");
1131   Объявляет — bool bConnectionDropped = false;
1132   Если (Connection.RunCommand(TEXT("print"), Parameters, Records, ResultInfo, FOnIsCancelled(), bConnectionDropped))
1134     Если (Records.Num() < 1 || Records[0][TEXT("depotFile")] != ConfigSrc)
1136       Вызывает FMessageLog("SourceControl").Error(GeneralErrorMessage)
1137       Возвращает false
1140   Иначе
1142     Вызывает FMessageLog("SourceControl").Error(GeneralErrorMessage)
1144     Перебор — for (const FText& ErrorMsg : ResultInfo.ErrorMessages)
1146       Вызывает FMessageLog("SourceControl").Error(ErrorMsg)
1149     Возвращает false
1152 Иначе
1154   Вызывает FMessageLog("SourceControl").Error(LOCTEXT("StatusBranchConfigNoConnection", "Unable to retrieve status branch configuration from depot, no connection"))
1155   Возвращает false
1158 Возвращает true
```

<a id="sym-152930"></a>

## FPerforceSourceControlProvider::RegisterStateBranches

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 1161 · function

```
void FPerforceSourceControlProvider::RegisterStateBranches(const TArray<FString> & BranchNames,const FString & ContentRootIn)
```

Возвращает результат RegisterStateBranches с аргументами BranchNames, TArray<FString> { ContentRootIn }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1161–1164

```
1163 Возвращает RegisterStateBranches(BranchNames, TArray<FString> { ContentRootIn })
```

<a id="sym-152931"></a>

## FPerforceSourceControlProvider::RegisterStateBranches

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 1166 · function

```
void FPerforceSourceControlProvider::RegisterStateBranches(const TArray<FString> & BranchNames,const TArray<FString> & ContentRootsIn)
```

AST · строки 1166–1170

```
1168 Записывает в StatusBranchNames значение BranchNames
1169 Записывает в ContentRoots значение ContentRootsIn
```

<a id="sym-152932"></a>

## FPerforceSourceControlProvider::GetStateBranchIndex

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 1172 · function

```
int32 FPerforceSourceControlProvider::GetStateBranchIndex(const FString & BranchName) const
```

Возвращает результат StatusBranchNames.IndexOfByKey с аргументами BranchName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1172–1175

```
1174 Возвращает StatusBranchNames.IndexOfByKey(BranchName)
```

<a id="sym-152933"></a>

## FPerforceSourceControlProvider::GetStateBranchAtIndex

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.cpp, строка 1177 · function

```
bool FPerforceSourceControlProvider::GetStateBranchAtIndex(int32 BranchIndex,FString & OutBranchName) const
```

AST · строки 1177–1185

```
1179 Если (StatusBranchNames.IsValidIndex(BranchIndex))
1181   Записывает в OutBranchName значение StatusBranchNames[BranchIndex]
1182   Возвращает !OutBranchName.IsEmpty()
1184 Возвращает false
```

<a id="sym-152934"></a>

## FPerforceSourceControlProvider::FPerforceSourceControlProvider

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 25 · prototype

```
FPerforceSourceControlProvider::FPerforceSourceControlProvider()
```

[Разбор связанной реализации](symbols-0153.md#sym-152867)

<a id="sym-152935"></a>

## FPerforceSourceControlProvider::FPerforceSourceControlProvider

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 26 · prototype

```
FPerforceSourceControlProvider::FPerforceSourceControlProvider(const FStringView & OwnerName,const FSourceControlInitSettings & InitialSettings)
```

[Разбор связанной реализации](symbols-0153.md#sym-152868)

<a id="sym-152936"></a>

## FPerforceSourceControlProvider::~FPerforceSourceControlProvider

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 27 · prototype

```
FPerforceSourceControlProvider::~FPerforceSourceControlProvider()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-152937"></a>

## FPerforceSourceControlProvider::Init

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 30 · prototype

```
void FPerforceSourceControlProvider::Init(bool bForceConnection=true)
```

[Разбор связанной реализации](symbols-0153.md#sym-152869)

Комментарий исходника

```
ISourceControlProvider implementation
```

<a id="sym-152938"></a>

## FPerforceSourceControlProvider::Init

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 31 · prototype

```
FInitResult FPerforceSourceControlProvider::Init(EInitFlags Flags)
```

[Разбор связанной реализации](symbols-0153.md#sym-152870)

<a id="sym-152939"></a>

## FPerforceSourceControlProvider::Close

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 32 · prototype

```
void FPerforceSourceControlProvider::Close()
```

[Разбор связанной реализации](symbols-0153.md#sym-152871)

<a id="sym-152940"></a>

## FPerforceSourceControlProvider::GetStatusText

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 33 · prototype

```
FText FPerforceSourceControlProvider::GetStatusText() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152874)

<a id="sym-152941"></a>

## FPerforceSourceControlProvider::GetStatus

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 34 · prototype

```
TMap<EStatus,FString> FPerforceSourceControlProvider::GetStatus() const
```

Реализация для этой записи пока не установлена.

<a id="sym-152942"></a>

## FPerforceSourceControlProvider::IsEnabled

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 35 · prototype

```
bool FPerforceSourceControlProvider::IsEnabled() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152876)

<a id="sym-152943"></a>

## FPerforceSourceControlProvider::IsAvailable

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 36 · prototype

```
bool FPerforceSourceControlProvider::IsAvailable() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152877)

<a id="sym-152944"></a>

## FPerforceSourceControlProvider::GetName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 37 · prototype

```
const FName & FPerforceSourceControlProvider::GetName(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-152945"></a>

## FPerforceSourceControlProvider::QueryStateBranchConfig

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 38 · prototype

```
bool FPerforceSourceControlProvider::QueryStateBranchConfig(const FString & ConfigSrc,const FString & ConfigDest)
```

[Разбор связанной реализации](symbols-0153.md#sym-152929)

<a id="sym-152946"></a>

## FPerforceSourceControlProvider::RegisterStateBranches

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 39 · prototype

```
void FPerforceSourceControlProvider::RegisterStateBranches(const TArray<FString> & BranchNames,const FString & ContentRootIn)
```

[Разбор связанной реализации](symbols-0153.md#sym-152930)

<a id="sym-152947"></a>

## FPerforceSourceControlProvider::RegisterStateBranches

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 40 · prototype

```
void FPerforceSourceControlProvider::RegisterStateBranches(const TArray<FString> & BranchNames,const TArray<FString> & ContentRootsIn)
```

[Разбор связанной реализации](symbols-0153.md#sym-152931)

<a id="sym-152948"></a>

## FPerforceSourceControlProvider::GetStateBranchIndex

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 41 · prototype

```
int32 FPerforceSourceControlProvider::GetStateBranchIndex(const FString & BranchName) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152932)

<a id="sym-152949"></a>

## FPerforceSourceControlProvider::GetStateBranchAtIndex

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 42 · prototype

```
bool FPerforceSourceControlProvider::GetStateBranchAtIndex(int32 BranchIndex,FString & OutBranchName) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152933)

<a id="sym-152950"></a>

## FPerforceSourceControlProvider::GetState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 43 · prototype

```
ECommandResult::Type FPerforceSourceControlProvider::GetState(const TArray<FString> & InFiles,TArray<FSourceControlStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

Реализация для этой записи пока не установлена.

<a id="sym-152951"></a>

## FPerforceSourceControlProvider::GetState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 44 · prototype

```
ECommandResult::Type FPerforceSourceControlProvider::GetState(const TArray<FSourceControlChangelistRef> & InChangelists,TArray<FSourceControlChangelistStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0153.md#sym-152890)

<a id="sym-152952"></a>

## FPerforceSourceControlProvider::GetCachedStateByPredicate

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 45 · prototype

```
TArray<FSourceControlStateRef> FPerforceSourceControlProvider::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlStateRef &)> Predicate) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152893)

<a id="sym-152953"></a>

## FPerforceSourceControlProvider::RegisterSourceControlStateChanged_Handle

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 46 · prototype

```
FDelegateHandle FPerforceSourceControlProvider::RegisterSourceControlStateChanged_Handle(const FSourceControlStateChanged::FDelegate & SourceControlStateChanged)
```

[Разбор связанной реализации](symbols-0153.md#sym-152895)

<a id="sym-152954"></a>

## FPerforceSourceControlProvider::UnregisterSourceControlStateChanged_Handle

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 47 · prototype

```
void FPerforceSourceControlProvider::UnregisterSourceControlStateChanged_Handle(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0153.md#sym-152896)

<a id="sym-152955"></a>

## FPerforceSourceControlProvider::Execute

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 48 · prototype

```
ECommandResult::Type FPerforceSourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency=EConcurrency::Synchronous,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0153.md#sym-152897)

<a id="sym-152956"></a>

## FPerforceSourceControlProvider::CanExecuteOperation

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 49 · prototype

```
bool FPerforceSourceControlProvider::CanExecuteOperation(const FSourceControlOperationRef & InOperation) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152898)

<a id="sym-152957"></a>

## FPerforceSourceControlProvider::CanCancelOperation

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 50 · prototype

```
bool FPerforceSourceControlProvider::CanCancelOperation(const FSourceControlOperationRef & InOperation) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152899)

<a id="sym-152958"></a>

## FPerforceSourceControlProvider::CancelOperation

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 51 · prototype

```
void FPerforceSourceControlProvider::CancelOperation(const FSourceControlOperationRef & InOperation)
```

[Разбор связанной реализации](symbols-0153.md#sym-152900)

<a id="sym-152959"></a>

## FPerforceSourceControlProvider::UsesLocalReadOnlyState

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 52 · prototype

```
bool FPerforceSourceControlProvider::UsesLocalReadOnlyState() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152901)

<a id="sym-152960"></a>

## FPerforceSourceControlProvider::UsesChangelists

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 53 · prototype

```
bool FPerforceSourceControlProvider::UsesChangelists() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152902)

<a id="sym-152961"></a>

## FPerforceSourceControlProvider::UsesUncontrolledChangelists

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 54 · prototype

```
bool FPerforceSourceControlProvider::UsesUncontrolledChangelists() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152903)

<a id="sym-152962"></a>

## FPerforceSourceControlProvider::UsesCheckout

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 55 · prototype

```
bool FPerforceSourceControlProvider::UsesCheckout() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152904)

<a id="sym-152963"></a>

## FPerforceSourceControlProvider::UsesFileRevisions

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 56 · prototype

```
bool FPerforceSourceControlProvider::UsesFileRevisions() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152905)

<a id="sym-152964"></a>

## FPerforceSourceControlProvider::UsesSnapshots

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 57 · prototype

```
bool FPerforceSourceControlProvider::UsesSnapshots() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152906)

<a id="sym-152965"></a>

## FPerforceSourceControlProvider::UsesSoftRevertOnDelete

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 58 · prototype

```
bool FPerforceSourceControlProvider::UsesSoftRevertOnDelete() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152907)

<a id="sym-152966"></a>

## FPerforceSourceControlProvider::AllowsDiffAgainstDepot

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 59 · prototype

```
bool FPerforceSourceControlProvider::AllowsDiffAgainstDepot() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152908)

<a id="sym-152967"></a>

## FPerforceSourceControlProvider::HasChangesToSync

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 60 · prototype

```
TOptional<bool> FPerforceSourceControlProvider::HasChangesToSync() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152909)

<a id="sym-152968"></a>

## FPerforceSourceControlProvider::HasChangesToCheckIn

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 61 · prototype

```
TOptional<bool> FPerforceSourceControlProvider::HasChangesToCheckIn() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152910)

<a id="sym-152969"></a>

## FPerforceSourceControlProvider::Tick

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 62 · prototype

```
void FPerforceSourceControlProvider::Tick()
```

[Разбор связанной реализации](symbols-0153.md#sym-152912)

<a id="sym-152970"></a>

## FPerforceSourceControlProvider::GetLabels

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 63 · prototype

```
TArray<TSharedRef<class ISourceControlLabel>> FPerforceSourceControlProvider::GetLabels(const FString & InMatchingSpec) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152914)

<a id="sym-152971"></a>

## FPerforceSourceControlProvider::GetChangelists

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 64 · prototype

```
TArray<FSourceControlChangelistRef> FPerforceSourceControlProvider::GetChangelists(EStateCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0153.md#sym-152915)

<a id="sym-152972"></a>

## FPerforceSourceControlProvider::TryToDownloadFileFromBackgroundThread

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 66 · prototype

```
bool FPerforceSourceControlProvider::TryToDownloadFileFromBackgroundThread(const TSharedRef<class FDownloadFile> & InOperation,const TArray<FString> & InFiles)
```

[Разбор связанной реализации](symbols-0153.md#sym-152918)

<a id="sym-152973"></a>

## FPerforceSourceControlProvider::SwitchWorkspace

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 67 · prototype

```
ECommandResult::Type FPerforceSourceControlProvider::SwitchWorkspace(FStringView NewWorkspaceName,FSourceControlResultInfo & OutResultInfo,FString * OutOldWorkspaceName)
```

[Разбор связанной реализации](symbols-0153.md#sym-152919)

<a id="sym-152974"></a>

## FPerforceSourceControlProvider::MakeSettingsWidget

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 70 · prototype

```
TSharedRef<class SWidget> FPerforceSourceControlProvider::MakeSettingsWidget() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152920)

<a id="sym-152975"></a>

## FPerforceSourceControlProvider::GetTicket

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 76 · prototype

```
const FString & FPerforceSourceControlProvider::GetTicket() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152881)

Комментарий исходника

```
Get the P4 ticket we will use for connections
```

<a id="sym-152976"></a>

## FPerforceSourceControlProvider::GetOwnerName

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 79 · prototype

```
const FString & FPerforceSourceControlProvider::GetOwnerName() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152882)

Комментарий исходника

```
Returns the name of the system that owns the provider
```

<a id="sym-152977"></a>

## FPerforceSourceControlProvider::SetLastErrors

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 82 · prototype

```
void FPerforceSourceControlProvider::SetLastErrors(const TArray<FText> & InErrors)
```

[Разбор связанной реализации](symbols-0153.md#sym-152884)

Комментарий исходника

```
Set list of error messages that occurred after last perforce command
```

<a id="sym-152978"></a>

## FPerforceSourceControlProvider::IsLoginError

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 85 · prototype

```
bool FPerforceSourceControlProvider::IsLoginError() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152885)

Комментарий исходника

```
Did most recent command generate a login error
```

<a id="sym-152979"></a>

## FPerforceSourceControlProvider::SetIsWorkspaceValidForProject

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 88 · prototype

```
void FPerforceSourceControlProvider::SetIsWorkspaceValidForProject(const bool bInIsWorkspaceValidForProject)
```

[Разбор связанной реализации](symbols-0153.md#sym-152886)

Комментарий исходника

```
Sets whether or not the current workspace maps to the current project directory
```

<a id="sym-152980"></a>

## FPerforceSourceControlProvider::GetLastErrors

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 91 · prototype

```
TArray<FText> FPerforceSourceControlProvider::GetLastErrors() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152887)

Комментарий исходника

```
Get list of error messages that occurred after last perforce command
```

<a id="sym-152981"></a>

## FPerforceSourceControlProvider::GetNumLastErrors

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 94 · prototype

```
int32 FPerforceSourceControlProvider::GetNumLastErrors() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152888)

Комментарий исходника

```
Get number of error messages seen after running last perforce command
```

<a id="sym-152982"></a>

## FPerforceSourceControlProvider::GetStateInternal

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 97 · prototype

```
TSharedRef<FPerforceSourceControlState,ESPMode::ThreadSafe> FPerforceSourceControlProvider::GetStateInternal(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0153.md#sym-152872)

Комментарий исходника

```
Helper function used to update state cache
```

<a id="sym-152983"></a>

## FPerforceSourceControlProvider::GetStateInternal

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 100 · prototype

```
TSharedRef<FPerforceSourceControlChangelistState,ESPMode::ThreadSafe> FPerforceSourceControlProvider::GetStateInternal(const FPerforceSourceControlChangelist & InChangelist)
```

[Разбор связанной реализации](symbols-0153.md#sym-152873)

Комментарий исходника

```
Helper function used to update changelists state cache
```

<a id="sym-152984"></a>

## FPerforceSourceControlProvider::EstablishPersistentConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 110 · prototype

```
bool FPerforceSourceControlProvider::EstablishPersistentConnection(FSourceControlResultInfo * OutResultInfo)
```

[Разбор связанной реализации](symbols-0153.md#sym-152878)

Комментарий исходника

```
Connects to the source control server if the persistent connection is not already established.

@param OutResultInfo Optional structure to store errors encountered while creating the connection.
                     When set to nullptr, errors will be immediately logged.

@return true if the connection is established or became established and false if the connection failed.
```

<a id="sym-152985"></a>

## FPerforceSourceControlProvider::ResetPersistentConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 112 · prototype

```
void FPerforceSourceControlProvider::ResetPersistentConnection()
```

[Разбор связанной реализации](symbols-0153.md#sym-152879)

<a id="sym-152986"></a>

## FPerforceSourceControlProvider::GetPersistentConnection

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 115 · function

```
class:FPerforceConnection * FPerforceSourceControlProvider::GetPersistentConnection()
```

Возвращает результат PersistentConnection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает PersistentConnection.Get()
```

<a id="sym-152987"></a>

## FPerforceSourceControlProvider::RemoveFileFromCache

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 121 · prototype

```
bool FPerforceSourceControlProvider::RemoveFileFromCache(const FString & Filename)
```

[Разбор связанной реализации](symbols-0153.md#sym-152891)

Комментарий исходника

```
Remove a named file from the state cache
```

<a id="sym-152988"></a>

## FPerforceSourceControlProvider::RemoveChangelistFromCache

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 124 · prototype

```
bool FPerforceSourceControlProvider::RemoveChangelistFromCache(const FPerforceSourceControlChangelist & Changelist)
```

[Разбор связанной реализации](symbols-0153.md#sym-152892)

Комментарий исходника

```
Remove a changelist from the state cache
```

<a id="sym-152989"></a>

## FPerforceSourceControlProvider::GetCachedStateByPredicate

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 127 · prototype

```
TArray<FSourceControlChangelistStateRef> FPerforceSourceControlProvider::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlChangelistStateRef &)> Predicate) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152894)

Комментарий исходника

```
Returns a list of changelists from the cache based on a given predicate
```

<a id="sym-152990"></a>

## FPerforceSourceControlProvider::AccessSettings

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 130 · prototype

```
const FPerforceSourceControlSettings & FPerforceSourceControlProvider::AccessSettings() const
```

[Разбор связанной реализации](symbols-0153.md#sym-152922)

Комментарий исходника

```
Returns the settings for the current source control provider
```

<a id="sym-152991"></a>

## FPerforceSourceControlProvider::AccessSettings

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 133 · prototype

```
FPerforceSourceControlSettings & FPerforceSourceControlProvider::AccessSettings()
```

[Разбор связанной реализации](symbols-0153.md#sym-152923)

Комментарий исходника

```
Returns the settings for the current source control provider
```

<a id="sym-152992"></a>

## FPerforceSourceControlProvider::Create

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 137 · prototype

```
TUniquePtr<ISourceControlProvider> FPerforceSourceControlProvider::Create(const FStringView & OwnerName,const FSourceControlInitSettings & InitialSettings) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152921)

Комментарий исходника

```
Instantiates and returns a new FPerforceSourceControlProvider
```

<a id="sym-152993"></a>

## FPerforceSourceControlProvider::SaveConnectionSettings

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 139 · prototype

```
void FPerforceSourceControlProvider::SaveConnectionSettings()
```

[Разбор связанной реализации](symbols-0153.md#sym-152924)

<a id="sym-152994"></a>

## FPerforceSourceControlProvider::CreateWorker

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 142 · prototype

```
TSharedPtr<class IPerforceSourceControlWorker,ESPMode::ThreadSafe> FPerforceSourceControlProvider::CreateWorker(const FName & InOperationName)
```

[Разбор связанной реализации](symbols-0153.md#sym-152925)

Комментарий исходника

```
Helper function used to create a worker for a particular operation
```

<a id="sym-152995"></a>

## FPerforceSourceControlProvider::OutputCommandMessages

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 147 · prototype

```
void FPerforceSourceControlProvider::OutputCommandMessages(const FPerforceSourceControlCommand & InCommand) const
```

[Разбор связанной реализации](symbols-0153.md#sym-152911)

Комментарий исходника

```
Logs any messages that a command needs to output.
```

<a id="sym-152996"></a>

## FPerforceSourceControlProvider::ParseCommandLineSettings

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 153 · prototype

```
ISourceControlProvider::FInitResult FPerforceSourceControlProvider::ParseCommandLineSettings(EInitFlags Flags)
```

[Разбор связанной реализации](symbols-0153.md#sym-152880)

Комментарий исходника

```
Loads user/SCC information from the INI file and can attempt to make a connection to the server if requested by
the Flags parameter.
```

<a id="sym-152997"></a>

## FPerforceSourceControlProvider::ExecuteSynchronousCommand

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 160 · prototype

```
ECommandResult::Type FPerforceSourceControlProvider::ExecuteSynchronousCommand(FPerforceSourceControlCommand & InCommand,const FText & Task,bool bSuppressResponseMsg)
```

[Разбор связанной реализации](symbols-0153.md#sym-152926)

Комментарий исходника

```
Helper function for running command 'synchronously'.
This really doesn't execute synchronously; rather it adds the command to the queue & does not return until
the command is completed.
```

<a id="sym-152998"></a>

## FPerforceSourceControlProvider::IssueCommand

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlProvider.h, строка 165 · prototype

```
ECommandResult::Type FPerforceSourceControlProvider::IssueCommand(FPerforceSourceControlCommand & InCommand,const bool bSynchronous)
```

[Разбор связанной реализации](symbols-0153.md#sym-152928)

Комментарий исходника

```
Run a command synchronously or asynchronously.
```

<a id="sym-152999"></a>

## FPerforceSourceControlRevision::FPerforceSourceControlRevision

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 14 · function

```
FPerforceSourceControlRevision::FPerforceSourceControlRevision(FPerforceSourceControlProvider & InSCCProvider)
```

AST · строки 14–22

```
15 Инициализирует — : RevisionNumber(0) , Date(0) , ChangelistNumber(0) , FileSize(0) , bIsShelve(false) , SCCProvider(InSCCProvider)
21 Пустое тело функции.
```

<a id="sym-153000"></a>

## FPerforceSourceControlRevision::Get

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/Private/PerforceSourceControlRevision.cpp, строка 24 · function

```
bool FPerforceSourceControlRevision::Get(FString & InOutFilename,EConcurrency::Type InConcurrency) const
```

AST · строки 24–37

```
26 Объявляет — FScopedPerforceConnection ScopedConnection(InConcurrency, GetSCCProvider());
27 Если (ScopedConnection.IsValid())
29   Объявляет — FPerforceConnection& Connection = ScopedConnection.GetConnection();
31   Возвращает Get(InOutFilename, Connection)
33 Иначе
35   Возвращает false
```

