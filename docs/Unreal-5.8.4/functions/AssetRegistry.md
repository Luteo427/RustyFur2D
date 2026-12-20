# AssetRegistry

[Все модули](README.md)

## `` AssetRegistry:GetAllAssets ``

Получает данные для всех ресурсов в реестре.
Возможно, при этом способе скорость выполнения будет низкой. По возможности используйте фильтр во избежание повторения проходов по всему реестру.

@param OutAssetData список ресурсов по этому пути

Результат — `` bool ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutAssetData `` | `` TArray<FAssetData> `` | out | — |
| `` bIncludeOnlyOnDiskAssets `` | `` bool `` | — | `` false `` |

`` /Script/AssetRegistry.AssetRegistry:GetAllAssets ``

## `` AssetRegistry:GetAllCachedPaths ``

Выдаёт список всех путей, которые в данный момент кэшированы

Результат — `` void ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutPathList `` | `` TArray<FString> `` | out | — |

`` /Script/AssetRegistry.AssetRegistry:GetAllCachedPaths ``

## `` AssetRegistry:GetAncestorClassNames ``

Возвращает значение true, если удалось найти родительские классы указанного ClassName. В этом случае OutAncestorClassNames содержит список
всех его родительских классов. Это может занять больше времени, если не включён режим временного кэширования.

Результат — `` bool ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ClassPathName `` | `` FTopLevelAssetPath `` | — | — |
| `` OutAncestorClassNames `` | `` TArray<FTopLevelAssetPath> `` | out | — |

`` /Script/AssetRegistry.AssetRegistry:GetAncestorClassNames ``

## `` AssetRegistry:GetAssetByObjectPath ``

В метаданных движка назначение этой функции не описано.

Результат — `` FAssetData ``.

Категория — AssetRegistry.

Флаги — Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectPath `` | `` FName `` | const | — |
| `` bIncludeOnlyOnDiskAssets `` | `` bool `` | — | `` false `` |

`` /Script/AssetRegistry.AssetRegistry:GetAssetByObjectPath ``

## `` AssetRegistry:GetAssets ``

Получает данные для всех ресурсов, соответствующих фильтру.
Если в массиве компонента имеется хотя бы один элемент, возвращаемые ресурсы должны удовлетворять всем компонентам фильтра.
Ресурсы будут удовлетворять компоненту, если они будут соответствовать любому из его элементов.

@param Filter фильтр, применяемый к ресурсам в AssetRegistry
@param OutAssetData список ресурсов по этому пути
@param bSkipARFilteredAssets Если true, пропускает объекты, возвращающие true для IsAsset, но не являющиеся ресурсами на текущей платформе.

Результат — `` bool ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Filter `` | `` FARFilter `` | out, reference, const | — |
| `` OutAssetData `` | `` TArray<FAssetData> `` | out | — |
| `` bSkipARFilteredAssets `` | `` bool `` | — | `` true `` |

`` /Script/AssetRegistry.AssetRegistry:GetAssets ``

## `` AssetRegistry:GetAssetsByClass ``

Получает данные ресурсов для всех ресурсов с предоставленным классом

@param ClassPathName полный путь к названию класса запрошенных ресурсов в структуре TopLevelAssetPath.
@param OutAssetData список ресурсов по данному пути
@param bSearchSubClasses если true, все подклассы допущенного класса тоже будут включены в поиск

Результат — `` bool ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ClassPathName `` | `` FTopLevelAssetPath `` | — | — |
| `` OutAssetData `` | `` TArray<FAssetData> `` | out | — |
| `` bSearchSubClasses `` | `` bool `` | — | `` false `` |

`` /Script/AssetRegistry.AssetRegistry:GetAssetsByClass ``

## `` AssetRegistry:GetAssetsByPackageName ``

Получает данные ресурсов в пакете с указанным названием пакета

@param PackageName Название пакета запрошенных ресурсов (например: /Game/MyFolder/MyAsset)
@param OutAssetData Список ресурсов по указанному пути
@param bIncludeOnlyOnDiskAssets Если true, использовать только DiskGatheredData и не вычислять из UObjects.
       @see IAssetRegistry Заголовок класса для bIncludeOnlyOnDiskAssets.
@param bSkipARFilteredAssets Если true, пропускает объекты, возвращающие true для IsAsset, но не являющиеся ресурсами на текущей платформе.

Результат — `` bool ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PackageName `` | `` FName `` | — | — |
| `` OutAssetData `` | `` TArray<FAssetData> `` | out | — |
| `` bIncludeOnlyOnDiskAssets `` | `` bool `` | — | `` false `` |
| `` bSkipARFilteredAssets `` | `` bool `` | — | `` true `` |

`` /Script/AssetRegistry.AssetRegistry:GetAssetsByPackageName ``

## `` AssetRegistry:GetAssetsByPath ``

Получает данные всех ресурсов по указанному пути к папке

@param PackagePath Путь, по которому запрашиваются данные ресурсов (например: /Game/MyFolder)
@param OutAssetData Список ресурсов по данному пути
@param bIncludeOnlyOnDiskAssets Если true, использовать только DiskGatheredData и не вычислять из UObjects.
       @see IAssetRegistry Заголовок класса для bIncludeOnlyOnDiskAssets.
@param bRecursive Если true, поиск всех предоставленных путей будет происходить рекурсивно

Результат — `` bool ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PackagePath `` | `` FName `` | — | — |
| `` OutAssetData `` | `` TArray<FAssetData> `` | out | — |
| `` bRecursive `` | `` bool `` | — | `` false `` |
| `` bIncludeOnlyOnDiskAssets `` | `` bool `` | — | `` false `` |

`` /Script/AssetRegistry.AssetRegistry:GetAssetsByPath ``

## `` AssetRegistry:GetAssetsByPaths ``

Получает данные всех ресурсов по любому из указанных путей к папкам

@param PackagePaths Пути, по которым запрашиваются данные ресурсов (например: /Game/MyFolder)
@param OutAssetData  Список ресурсов по данному пути
@param bIncludeOnlyOnDiskAssets Если true, использовать только DiskGatheredData и не вычислять из UObjects.
       @see IAssetRegistry Заголовок класса для bIncludeOnlyOnDiskAssets.
@param bRecursive Если true, поиск всех предоставленных путей будет происходить рекурсивно

Результат — `` bool ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PackagePaths `` | `` TArray<FName> `` | — | — |
| `` OutAssetData `` | `` TArray<FAssetData> `` | out | — |
| `` bRecursive `` | `` bool `` | — | `` false `` |
| `` bIncludeOnlyOnDiskAssets `` | `` bool `` | — | `` false `` |

`` /Script/AssetRegistry.AssetRegistry:GetAssetsByPaths ``

## `` AssetRegistry:GetDerivedClassNames ``

Возвращает названия всех классов, производных от классов с указанными названиями, кроме тех, названия которых совпадают
с названиями исключённых классов. Это может занять больше времени, если не включён режим временного кэширования.

Результат — `` void ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ClassNames `` | `` TArray<FTopLevelAssetPath> `` | out, reference, const | — |
| `` ExcludedClassNames `` | `` TSet<FTopLevelAssetPath> `` | out, reference, const | — |
| `` OutDerivedClassNames `` | `` TSet<FTopLevelAssetPath> `` | out | — |

`` /Script/AssetRegistry.AssetRegistry:GetDerivedClassNames ``

## `` AssetRegistry:GetInMemoryAssets ``

Получает данные только для ресурсов в памяти, соответствующих фильтру.
Возвращает ресурсы, которые были бы исключены при вызове GetAssets со значением true для параметра bIncludeOnlyOnDiskAssets.
@note Этот метод ИГНОРИРУЕТ значение bIncludeOnlyOnDiskAssets в предоставленном фильтре.
Если в массиве компонента имеется хотя бы один элемент, возвращаемые ресурсы должны удовлетворять всем компонентам фильтра.
Ресурсы будут удовлетворять компоненту, если они будут соответствовать любому из его элементов.

@param Filter Фильтр, применяемый к ресурсам в AssetRegistry
@param OutAssetData Список ресурсов по этому пути
@param bSkipARFilteredAssets Если true, пропускает объекты, возвращающие true для IsAsset, но не являющиеся ресурсами на текущей платформе.

Результат — `` bool ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Filter `` | `` FARFilter `` | out, reference, const | — |
| `` OutAssetData `` | `` TArray<FAssetData> `` | out | — |
| `` bSkipARFilteredAssets `` | `` bool `` | — | `` true `` |

`` /Script/AssetRegistry.AssetRegistry:GetInMemoryAssets ``

## `` AssetRegistry:GetSubPaths ``

Получает список всех путей, которые в данный момент кэшированы, под допущенным базовым путём

Результат — `` void ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBasePath `` | `` FString `` | — | — |
| `` OutPathList `` | `` TArray<FString> `` | out | — |
| `` bInRecurse `` | `` bool `` | — | — |

`` /Script/AssetRegistry.AssetRegistry:GetSubPaths ``

## `` AssetRegistry:HasAssets ``

Указанный путь содержит ресурсы, при возможности также проверить подпути?

@param PackagePath Путь, по которому запрашиваются данные ресурсов (например: /Game/MyFolder)
@param bRecursive Если true, то указанный путь будет проверяться рекурсивно

Результат — `` bool ``.

Категория — AssetRegistry.

Флаги — Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PackagePath `` | `` FName `` | const | — |
| `` bRecursive `` | `` bool `` | const | `` false `` |

`` /Script/AssetRegistry.AssetRegistry:HasAssets ``

## `` AssetRegistry:IsLoadingAssets ``

Возвращает true, если реестр ресурсов в настоящее время выполняет загрузку файлов и в нём пока нет информации обо всех ресурсах.
Это устаревшая функция, которая возвращает true только в том случае, если реестр ресурсов выполняет первоначальный поиск ресурсов.
Предпочтительно использовать IsGathering(), чтобы узнать, загружает ли реестр ресурсов файлы в настоящее время.

Результат — `` bool ``.

Категория — AssetRegistry.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AssetRegistry.AssetRegistry:IsLoadingAssets ``

## `` AssetRegistry:IsSearchAllAssets ``

Метод SearchAllAssets вызван вручную или автоматически при запуске. В асинхронном режиме (в редакторе или при конвертировании в формат платформы), если
метод SearchAllAssets когда-либо вызывался,поиск в любом вновь подключённом каталоге будет производиться автоматически.

Результат — `` bool ``.

Категория — AssetRegistry.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AssetRegistry.AssetRegistry:IsSearchAllAssets ``

## `` AssetRegistry:IsSearchAsync ``

Выполняется поиск асинхронно (и был начат при запуске) или синхронно и по требованию, когда необходимы
ScanPathsSynchronous или SearchAllAssets.

Результат — `` bool ``.

Категория — AssetRegistry.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AssetRegistry.AssetRegistry:IsSearchAsync ``

## `` AssetRegistry:K2_GetAssetByObjectPath ``

Получает данные о ресурсах по указанному пути к объекту

@param ObjectPath Путь к объекту для поиска
@param bIncludeOnlyOnDiskAssets Если true, использовать только DiskGatheredData и не вычислять из UObjects.
       @see IAssetRegistry Заголовок класса для bIncludeOnlyOnDiskAssets.
@param bSkipARFilteredAssets Если true, пропускает объекты, возвращающие true для IsAsset, но не являющиеся ресурсами на текущей платформе.
@return Данные ресурсов; если объект не удалось найти, результат будет недействительным

Результат — `` FAssetData ``.

Категория — AssetRegistry.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectPath `` | `` FSoftObjectPath `` | out, reference, const | — |
| `` bIncludeOnlyOnDiskAssets `` | `` bool `` | — | `` false `` |
| `` bSkipARFilteredAssets `` | `` bool `` | — | `` true `` |

`` /Script/AssetRegistry.AssetRegistry:K2_GetAssetByObjectPath ``

## `` AssetRegistry:K2_GetDependencies ``

Получает список путей к объектам, на которые ссылается указанный пакет. (ТОЛЬКО для ссылок на диске)

@param PackageName Имя пакета, для которого необходимо собрать зависимости (например, /Game/MyFolder/MyAsset)
@param DependencyOptions Какие типы зависимостей следует включить в выходной список
@param OutDependencies Список пакетов, на которые ссылается пакет, имеющий путь PackageName

Результат — `` bool ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PackageName `` | `` FName `` | — | — |
| `` DependencyOptions `` | `` FAssetRegistryDependencyOptions `` | out, reference, const | — |
| `` OutDependencies `` | `` TArray<FName> `` | out | — |

`` /Script/AssetRegistry.AssetRegistry:K2_GetDependencies ``

## `` AssetRegistry:K2_GetReferencers ``

Получает список пакетов, ссылающихся на указанный пакет. (ТОЛЬКО для ссылок на диске)

@param PackageName           Имя пакета, для которого необходимо собрать зависимости (например, /Game/MyFolder/MyAsset)
@param ReferenceOptions     Какие типы ссылок следует включить в выходной список
@param OutDependencies       Список пакетов, на которые ссылается пакет, имеющий путь PackageName

Результат — `` bool ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PackageName `` | `` FName `` | — | — |
| `` ReferenceOptions `` | `` FAssetRegistryDependencyOptions `` | out, reference, const | — |
| `` OutReferencers `` | `` TArray<FName> `` | out | — |

`` /Script/AssetRegistry.AssetRegistry:K2_GetReferencers ``

## `` AssetRegistry:PrioritizeSearchPath ``

Если ресурсы в данный момент сканируются асинхронно по указанному пути, они будут просканированы
раньше других ресурсов.

Результат — `` void ``.

Категория — AssetRegistry.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PathToPrioritize `` | `` FString `` | — | — |

`` /Script/AssetRegistry.AssetRegistry:PrioritizeSearchPath ``

## `` AssetRegistry:RunAssetsThroughFilter ``

Удаляет из списка данных ресурсов пункты, не проходящие заданный фильтр

Результат — `` void ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetDataList `` | `` TArray<FAssetData> `` | out, reference | — |
| `` Filter `` | `` FARFilter `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistry:RunAssetsThroughFilter ``

## `` AssetRegistry:ScanFilesSynchronous ``

Сканировать указанные отдельные файлы прямо сейчас и заполнить реестр ресурсов. Если параметру bForceRescan присвоено значение true,
пути будут сканированы повторно, даже если они были сканированы ранее

Результат — `` void ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFilePaths `` | `` TArray<FString> `` | out, reference, const | — |
| `` bForceRescan `` | `` bool `` | — | `` false `` |

`` /Script/AssetRegistry.AssetRegistry:ScanFilesSynchronous ``

## `` AssetRegistry:ScanModifiedAssetFiles ``

Выполняет повторное сканирование указанных имён файлов. Используйте эту функцию, когда требуется обновить данные с диска

Результат — `` void ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFilePaths `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistry:ScanModifiedAssetFiles ``

## `` AssetRegistry:ScanPathsSynchronous ``

Рекурсивно сканировать указанные пути прямо сейчас и заполнить реестр ресурсов. Если параметру bForceRescan присвоено значение true,
пути будут сканированы повторно, даже если они были сканированы ранее

Результат — `` void ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPaths `` | `` TArray<FString> `` | out, reference, const | — |
| `` bForceRescan `` | `` bool `` | — | `` false `` |
| `` bIgnoreDenyListScanFilters `` | `` bool `` | — | `` false `` |

`` /Script/AssetRegistry.AssetRegistry:ScanPathsSynchronous ``

## `` AssetRegistry:SearchAllAssets ``

Поиск всех ресурсов на диске (может быть асинхронным или синхронным)

Результат — `` void ``.

Категория — AssetRegistry.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSynchronousSearch `` | `` bool `` | — | — |

`` /Script/AssetRegistry.AssetRegistry:SearchAllAssets ``

## `` AssetRegistry:UseFilterToExcludeAssets ``

Удаляет из списка данных ресурсов пункты, проходящие заданный фильтр

Результат — `` void ``.

Категория — AssetRegistry.

Флаги — Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetDataList `` | `` TArray<FAssetData> `` | out, reference | — |
| `` Filter `` | `` FARFilter `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistry:UseFilterToExcludeAssets ``

## `` AssetRegistry:WaitForCompletion ``

Дождитесь окончания сканирования. Если вызывается при запуске редактора до OnPostEngineInit и имеются ресурсы, использующие классы в
плагинах, которые ещё не загружены, WaitForCompletion без уведомления вернёт названия всех ещё не собранных ресурсов.

Результат — `` void ``.

Категория — AssetRegistry.

Флаги — Native, Public, BlueprintCallable.

`` /Script/AssetRegistry.AssetRegistry:WaitForCompletion ``

## `` AssetRegistry:WaitForPackage ``

Ожидает завершения сканирования указанного пакета

Результат — `` void ``.

Категория — AssetRegistry.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PackageName `` | `` FString `` | — | — |

`` /Script/AssetRegistry.AssetRegistry:WaitForPackage ``

## `` AssetRegistryHelpers:AssetHasEditorOnlyData ``

Возвращает значение true, если ресурс содержит данные только для редактора

Результат — `` bool ``.

Категория — Asset Data.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:AssetHasEditorOnlyData ``

## `` AssetRegistryHelpers:CreateAssetData ``

Создаёт данные ресурсов из UObject.

@param InAsset       Ресурс для создания данных ресурсов для
@param bAllowBlueprintClass  По умолчанию попытка создать данные ресурсов для класса схемы приводит к созданию таких данных для UBlueprint

Результат — `` FAssetData ``.

Категория — Asset Data.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAsset `` | `` UObject* `` | const | — |
| `` bAllowBlueprintClass `` | `` bool `` | — | `` false `` |

`` /Script/AssetRegistry.AssetRegistryHelpers:CreateAssetData ``

## `` AssetRegistryHelpers:FindAssetNativeClass ``

Возвращает первый исходный класс типа ресурсов, который можно найти.  Обычно используется FAssetData::GetClass(),
однако, если класс сгенерирован через схему, он может не загрузиться.  В этом случае используется GetAncestorClassNames
для поиска первого исходного суперкласса.  Это может занять больше времени, если не включён режим временного кэширования.

Результат — `` UClass* ``.

Категория — Asset Registry.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:FindAssetNativeClass ``

## `` AssetRegistryHelpers:GetAsset ``

Возвращает ресурс UObject, если он уже загружен, или загружает его, если он не загружен, и затем возвращает результат

Результат — `` UObject* ``.

Категория — Asset Data.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:GetAsset ``

## `` AssetRegistryHelpers:GetAssetRegistry ``

В метаданных движка назначение этой функции не описано.

Результат — `` TScriptInterface<IAssetRegistry> ``.

Категория — Asset Registry.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/AssetRegistry.AssetRegistryHelpers:GetAssetRegistry ``

## `` AssetRegistryHelpers:GetBlueprintAssets ``

Получает данные всех ресурсов схем, соответствующих фильтру. ClassPaths в фильтре указывает родительский класс схемы.

Результат — `` void ``.

Категория — Asset Registry.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFilter `` | `` FARFilter `` | out, reference, const | — |
| `` OutAssetData `` | `` TArray<FAssetData> `` | out | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:GetBlueprintAssets ``

## `` AssetRegistryHelpers:GetClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` UClass* ``.

Категория — Asset Data.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:GetClass ``

## `` AssetRegistryHelpers:GetDerivedClassAssetData ``

Получает список FAssetData для всех дочерних классов, загруженных и незагруженных, если у вас есть исходный UClass* для его преобразования
в FTopLevelAssetPath с помощью UClass::GetClassPathName. Список производных типов может оказаться довольно
большим, но эта функция пытается максимально эффективно справляться с большими наборами ресурсов.

Результат — `` void ``.

Категория — Asset Registry.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBaseClasses `` | `` TArray<FTopLevelAssetPath> `` | out, reference, const | — |
| `` OutDerivedClassAssetData `` | `` TArray<FAssetData> `` | out | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:GetDerivedClassAssetData ``

## `` AssetRegistryHelpers:GetExportTextName ``

Возвращает название ресурса в формате: Class\'ObjectPath\'

Результат — `` FString ``.

Категория — Asset Data.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:GetExportTextName ``

## `` AssetRegistryHelpers:GetFullName ``

Возвращает полное название ресурса в формате: Class ObjectPath

Результат — `` FString ``.

Категория — Asset Data.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:GetFullName ``

## `` AssetRegistryHelpers:GetTagValue ``

Получает связанное с данным тегом значение в виде строки

Результат — `` bool ``.

Категория — Asset Data.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |
| `` InTagName `` | `` FName `` | out, reference, const | — |
| `` OutTagValue `` | `` FString `` | out | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:GetTagValue ``

## `` AssetRegistryHelpers:IsAssetCooked ``

Возвращает значение true, если ресурс сконвертирован в формат платформы

Результат — `` bool ``.

Категория — Asset Data.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:IsAssetCooked ``

## `` AssetRegistryHelpers:IsAssetLoaded ``

Возвращает значение true, если ресурс загружен

Результат — `` bool ``.

Категория — Asset Data.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:IsAssetLoaded ``

## `` AssetRegistryHelpers:IsRedirector ``

Возвращает значение true, если этот ресурс является перенаправлением.

Результат — `` bool ``.

Категория — Asset Data.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:IsRedirector ``

## `` AssetRegistryHelpers:IsUAsset ``

Возвращает значение true, если это первичный ресурс в пакете, true для карт и ресурсов, но false для вторичных объектов, таких как указатели перенаправления классов

Результат — `` bool ``.

Категория — Asset Data.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:IsUAsset ``

## `` AssetRegistryHelpers:IsValid ``

Проверяет, ссылаются ли эти AssetData на ресурс или там стоит значение NULL

Результат — `` bool ``.

Категория — Asset Data.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:IsValid ``

## `` AssetRegistryHelpers:SetFilterTagsAndValues ``

Заполняет карту тегов и значений FARFilters прошедшими проверку тегами и значениями

Результат — `` FARFilter ``.

Категория — Asset Registry.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFilter `` | `` FARFilter `` | out, reference, const | — |
| `` InTagsAndValues `` | `` TArray<FTagAndValue> `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:SetFilterTagsAndValues ``

## `` AssetRegistryHelpers:SortByAssetName ``

Сортирует ресурсы по их названиям.

@param Assets Сортируемые ресурсы
@param SortOrder Сортировать по возрастанию или по убыванию

Результат — `` void ``.

Категория — Asset Registry.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Assets `` | `` TArray<FAssetData> `` | out, reference | — |
| `` SortOrder `` | `` EAssetRegistrySortOrder `` | — | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:SortByAssetName ``

## `` AssetRegistryHelpers:SortByPredicate ``

Сортирует массивы с учётом настраиваемого делегата схемы.

@param Assets Сортируемые ресурсы
@param SortingPredicate Реализует взаимосвязь "Лево"<= "Право"
@param SortOrder Сортировать по возрастанию или по убыванию

Результат — `` void ``.

Категория — Asset Registry.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Assets `` | `` TArray<FAssetData> `` | out, reference | — |
| `` SortingPredicate `` | `` FSortingPredicate `` | — | — |
| `` SortOrder `` | `` EAssetRegistrySortOrder `` | — | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:SortByPredicate ``

## `` AssetRegistryHelpers:SortingPredicate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Left `` | `` FAssetData `` | out, reference, const | — |
| `` Right `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:SortingPredicate__DelegateSignature ``

## `` AssetRegistryHelpers:ToSoftObjectPath ``

Преобразовать в SoftObjectPath для загрузки

Результат — `` FSoftObjectPath ``.

Категория — Asset Data.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/AssetRegistry.AssetRegistryHelpers:ToSoftObjectPath ``

