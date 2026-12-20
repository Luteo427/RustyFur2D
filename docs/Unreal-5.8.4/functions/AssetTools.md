# AssetTools

[Все модули](README.md)

## `` AdvancedCopyCompletedEvent__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSuccess `` | `` bool `` | — | — |
| `` AllCopiedAssets `` | `` TArray<FAssetRenameData> `` | out, reference, const | — |

`` /Script/AssetTools.AdvancedCopyCompletedEvent__DelegateSignature ``

## `` AssetCreateCancelledDynamic__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Factory `` | `` UFactory* `` | — | — |

`` /Script/AssetTools.AssetCreateCancelledDynamic__DelegateSignature ``

## `` AssetCreateCompleteDynamic__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Factory `` | `` UFactory* `` | — | — |
| `` NewObject `` | `` UObject* `` | — | — |

`` /Script/AssetTools.AssetCreateCompleteDynamic__DelegateSignature ``

## `` AssetTools:BeginAdvancedCopyPackages ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputNamesToCopy `` | `` TArray<FName> `` | out, reference, const | — |
| `` TargetPath `` | `` FString `` | — | — |
| `` OnCopyComplete `` | `` FAdvancedCopyCompletedEvent `` | out, reference, const | — |

`` /Script/AssetTools.AssetTools:BeginAdvancedCopyPackages ``

## `` AssetTools:CreateAsset ``

Создаёт ресурс с указанными именем, путём и фабрикой

@param AssetName имя нового ресурса
@param PackagePath пакет, который будет содержать новый ресурс
@param AssetClass класс нового ресурса
@param Factory фабрика, создающая новый ресурс
@param CallingContext необязательное название модуля или метода, вызывающего CreateAsset() — передаётся фабрике
@param bOverwriteExisting если true, перезаписывает существующий объект без запроса
@return новый ресурс или NULL в случае ошибки

Результат — `` UObject* ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetName `` | `` FString `` | — | — |
| `` PackagePath `` | `` FString `` | — | — |
| `` AssetClass `` | `` UClass* `` | — | — |
| `` Factory `` | `` UFactory* `` | — | — |
| `` CallingContext `` | `` FName `` | — | `` None `` |
| `` bOverwriteExisting `` | `` bool `` | — | `` false `` |

`` /Script/AssetTools.AssetTools:CreateAsset ``

## `` AssetTools:CreateAssetAsync ``

Асинхронно создаёт ресурс с указанными именем, путём и фабрикой

@param AssetName Имя нового ресурса
@param PackagePath Пакет, который будет содержать новый ресурс
@param AssetClass Класс нового ресурса
@param Factory Фабрика, которая будет создавать новый ресурс
@param OnComplete, вызываемая при успешном создании фабрикой ресурса
@param OnCancelled, вызываемая при отмене асинхронного метода
@param CallingContext Необязательное название модуля или метода, вызывающего CreateAsset() — это передаётся в фабрику
@param bOverwriteExisting если true, перезаписывает существующий объект без запроса
@return Новый ресурс либо NULL в случае ошибки

Результат — `` bool ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetName `` | `` FString `` | — | — |
| `` PackagePath `` | `` FString `` | — | — |
| `` AssetClass `` | `` UClass* `` | — | — |
| `` Factory `` | `` UFactory* `` | — | — |
| `` OnComplete `` | `` FAssetCreateCompleteDynamic `` | — | — |
| `` OnCancelled `` | `` FAssetCreateCancelledDynamic `` | — | — |
| `` CallingContext `` | `` FName `` | — | `` None `` |
| `` bOverwriteExisting `` | `` bool `` | — | `` false `` |

`` /Script/AssetTools.AssetTools:CreateAssetAsync ``

## `` AssetTools:CreateAssetWithDialog ``

Открывает диалоговое окно инструмента выбора ресурсов и создаёт ресурс с указанными именем и путём

Результат — `` UObject* ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetName `` | `` FString `` | — | — |
| `` PackagePath `` | `` FString `` | — | — |
| `` AssetClass `` | `` UClass* `` | — | — |
| `` Factory `` | `` UFactory* `` | — | — |
| `` CallingContext `` | `` FName `` | — | `` None `` |
| `` bCallConfigureProperties `` | `` bool `` | const | `` true `` |

`` /Script/AssetTools.AssetTools:CreateAssetWithDialog ``

## `` AssetTools:CreateAssetWithDialogAsync ``

Открывает диалоговое окно асинхронного создания ресурса.
@return True, если процесс успешно запущен.

Результат — `` bool ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetName `` | `` FString `` | — | — |
| `` PackagePath `` | `` FString `` | — | — |
| `` AssetClass `` | `` UClass* `` | — | — |
| `` Factory `` | `` UFactory* `` | — | — |
| `` OnComplete `` | `` FAssetCreateCompleteDynamic `` | — | — |
| `` OnCancelled `` | `` FAssetCreateCancelledDynamic `` | — | — |
| `` CallingContext `` | `` FName `` | — | `` None `` |

`` /Script/AssetTools.AssetTools:CreateAssetWithDialogAsync ``

## `` AssetTools:CreateUniqueAssetName ``

Создаёт уникальное название пакета и ресурса в формате InBasePackageName+InSuffix

Результат — `` void ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBasePackageName `` | `` FString `` | — | — |
| `` InSuffix `` | `` FString `` | — | — |
| `` OutPackageName `` | `` FString `` | out | — |
| `` OutAssetName `` | `` FString `` | out | — |

`` /Script/AssetTools.AssetTools:CreateUniqueAssetName ``

## `` AssetTools:DiffAgainstDepot ``

Попробовать сравнить локальную версию ресурса с последней версией в хранилище

@param InObject — объект для сравнения с хранилищем
@param InPackagePath — полный путь к пакету
@param InPackageName — название пакета

Результат — `` void ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InObject `` | `` UObject* `` | — | — |
| `` InPackagePath `` | `` FString `` | — | — |
| `` InPackageName `` | `` FString `` | — | — |

`` /Script/AssetTools.AssetTools:DiffAgainstDepot ``

## `` AssetTools:DiffAssets ``

Попытка установить различие между двумя ресурсами при помощи инструмента конкретного класса. Отсутствие действия, если для любого из ресурсов стоит NULL, либо если они не относятся к одному и тому же классу.

Результат — `` void ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OldAsset `` | `` UObject* `` | — | — |
| `` NewAsset `` | `` UObject* `` | — | — |
| `` OldRevision `` | `` FRevisionInfo `` | out, reference, const | — |
| `` NewRevision `` | `` FRevisionInfo `` | out, reference, const | — |

`` /Script/AssetTools.AssetTools:DiffAssets ``

## `` AssetTools:DuplicateAsset ``

Создаёт ресурс с указанным именем и путём. Использует OriginalObject в качестве дублирующего источника.

Результат — `` UObject* ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetName `` | `` FString `` | — | — |
| `` PackagePath `` | `` FString `` | — | — |
| `` OriginalObject `` | `` UObject* `` | — | — |

`` /Script/AssetTools.AssetTools:DuplicateAsset ``

## `` AssetTools:DuplicateAssetWithDialog ``

Открывает диалоговое окно инструмента выбора ресурсов и создаёт ресурс с указанными именем и путём. Использует OriginalObject в качестве дублирующего источника.

Результат — `` UObject* ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetName `` | `` FString `` | — | — |
| `` PackagePath `` | `` FString `` | — | — |
| `` OriginalObject `` | `` UObject* `` | — | — |

`` /Script/AssetTools.AssetTools:DuplicateAssetWithDialog ``

## `` AssetTools:DuplicateAssetWithDialogAndTitle ``

Открывает диалоговое окно инструмента выбора ресурсов и создаёт ресурс с указанными именем и путём.
Использует OriginalObject в качестве источника дублирования.
Использует DialogTitle в качестве заголовка диалогового окна.

Результат — `` UObject* ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetName `` | `` FString `` | — | — |
| `` PackagePath `` | `` FString `` | — | — |
| `` OriginalObject `` | `` UObject* `` | — | — |
| `` DialogTitle `` | `` FText `` | — | — |

`` /Script/AssetTools.AssetTools:DuplicateAssetWithDialogAndTitle ``

## `` AssetTools:ExportAssets ``

Экспортирует указанные объекты в файл.

@param       AssetsToExport                                  Список полных названий ресурсов (например, /Game/Path/Asset) для экспорта
@param       ExportPath                                              Путь к каталогу для экспорта.

Результат — `` void ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetsToExport `` | `` TArray<FString> `` | out, reference, const | — |
| `` ExportPath `` | `` FString `` | — | — |

`` /Script/AssetTools.AssetTools:ExportAssets ``

## `` AssetTools:ExportAssetsWithDialog ``

Экспортирует указанные объекты в файл. Сначала пользователю предлагается выбрать каталог для экспорта, а при необходимости — уникальный каталог для каждого файла.

@param       AssetsToExport                                  Список ресурсов для экспорта
@param       ExportPath                                              Путь к каталогу для экспорта в него.

Результат — `` void ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetsToExport `` | `` TArray<FString> `` | out, reference, const | — |
| `` bPromptForIndividualFilenames `` | `` bool `` | — | — |

`` /Script/AssetTools.AssetTools:ExportAssetsWithDialog ``

## `` AssetTools:FindSoftReferencesToObject ``

Возвращает список объектов, мягко ссылающихся на путь к данному мягкому объекту. В результате ресурсы будут загружены в память в целях проверки

Результат — `` void ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetObject `` | `` FSoftObjectPath `` | — | — |
| `` ReferencingObjects `` | `` TArray<UObject*> `` | out | — |

`` /Script/AssetTools.AssetTools:FindSoftReferencesToObject ``

## `` AssetTools:ImportAssetTasks ``

Импортирует ресурсы, используя указанные задачи.

@param ImportTasks    Задачи, определяющие порядок импорта каждого файла

Результат — `` void ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ImportTasks `` | `` TArray<UAssetImportTask*> `` | out, reference, const | — |

`` /Script/AssetTools.AssetTools:ImportAssetTasks ``

## `` AssetTools:ImportAssetsAutomated ``

Импортирует ресурсы, используя данные, полностью определённые заранее.  Не задаёт никаких вопросов пользователю и не выводит никаких модальных сообщений об ошибках

@param AutomatedImportData   Данные, определяющие способ импорта каждого файла
@return Список успешно импортированных ресурсов

Результат — `` TArray<UObject*> ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ImportData `` | `` UAutomatedAssetImportData* `` | const | — |

`` /Script/AssetTools.AssetTools:ImportAssetsAutomated ``

## `` AssetTools:ImportAssetsWithDialog ``

Открывает диалоговое окно открытия файла для выбора файлов, импортируемых по заданному пути.

@param DestinationPath       Путь для импорта файлов в
@return список успешно импортированных ресурсов

Результат — `` TArray<UObject*> ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DestinationPath `` | `` FString `` | — | — |

`` /Script/AssetTools.AssetTools:ImportAssetsWithDialog ``

## `` AssetTools:IsAssetReadOnly ``

Определяет, считать или нет ресурс доступным только для чтения при редактировании на основе его флагов и текущих разрешений (@see GetWritableFolderPermissionList).
@note При этом не проверяется состояние "только для чтения" самого файла и не выполняется контроль версий, поскольку проверяется только возможность редактирования ресурса в памяти, а не возможность сохранения правок на диск.

Результат — `` bool ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetTools.AssetTools:IsAssetReadOnly ``

## `` AssetTools:MigratePackages ``

Перенести пакеты и зависимости в другую папку

Результат — `` void ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PackageNamesToMigrate `` | `` TArray<FName> `` | out, reference, const | — |
| `` DestinationPath `` | `` FString `` | — | — |
| `` Options `` | `` FMigrationOptions `` | out, reference, const | `` () `` |

`` /Script/AssetTools.AssetTools:MigratePackages ``

## `` AssetTools:OpenEditorForAssets ``

Открывает редактор для ресурсов

Результат — `` void ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Assets `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/AssetTools.AssetTools:OpenEditorForAssets ``

## `` AssetTools:RenameAssets ``

Переименовывает ресурсы с помощью указанных имён.

Результат — `` bool ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetsAndNames `` | `` TArray<FAssetRenameData> `` | out, reference, const | — |

`` /Script/AssetTools.AssetTools:RenameAssets ``

## `` AssetTools:RenameAssetsWithDialog ``

Переименовывает ресурсы с помощью указанных имён.

Результат — `` EAssetRenameResult ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetsAndNames `` | `` TArray<FAssetRenameData> `` | out, reference, const | — |
| `` bAutoCheckout `` | `` bool `` | — | `` false `` |

`` /Script/AssetTools.AssetTools:RenameAssetsWithDialog ``

## `` AssetTools:RenameReferencingSoftObjectPaths ``

Функция, переименовывающая все объекты FSoftObjectPath со старым путём к ресурсу, записывая в них новый путь.

@param PackagesToCheck Пакеты для проверки на наличие ссылок на FSoftObjectPath.
@param AssetRedirectorMap Сопоставление старого пути к ресурсу и нового

Результат — `` void ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PackagesToCheck `` | `` TArray<UPackage*> `` | const | — |
| `` AssetRedirectorMap `` | `` TMap<FSoftObjectPath,FSoftObjectPath> `` | out, reference, const | — |

`` /Script/AssetTools.AssetTools:RenameReferencingSoftObjectPaths ``

## `` AssetToolsHelpers:GetAssetTools ``

В метаданных движка назначение этой функции не описано.

Результат — `` TScriptInterface<IAssetTools> ``.

Категория — Editor Scripting | Asset Tools.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/AssetTools.AssetToolsHelpers:GetAssetTools ``

