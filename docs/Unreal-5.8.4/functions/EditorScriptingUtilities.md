# EditorScriptingUtilities

[Все модули](README.md)

## `` EditorAssetLibrary:CheckoutAsset ``

Извлечь ресурс из Каталога ресурсов.
@param       AssetToCheckout         Путь к ресурсу, который необходимо извлечь.
@return      True, если операция завершается успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetToCheckout `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:CheckoutAsset ``

## `` EditorAssetLibrary:CheckoutDirectory ``

Извлечь ресурсы из каталога ресурсов. При необходимости будет выполнена загрузка ресурсов.
Будут извлечены все объекты, находящиеся в каталоге. Перед извлечением ресурсы будут загружены.
@param       DirectoryPath                     Каталог ресурсов, которые необходимо извлечь.
@param       bRecursive                      Если AssetPath является папкой, поиск будет выполняться рекурсивно и ресурсы будут извлечены из вложенных папок.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DirectoryPath `` | `` FString `` | — | — |
| `` bRecursive `` | `` bool `` | — | `` true `` |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:CheckoutDirectory ``

## `` EditorAssetLibrary:CheckoutLoadedAsset ``

Извлечь ресурс из Каталога ресурсов.
@param       AssetToCheckout         Ресурс для извлечения.
@return      True, если операция завершается успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetToCheckout `` | `` UObject* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:CheckoutLoadedAsset ``

## `` EditorAssetLibrary:CheckoutLoadedAssets ``

Извлечь ресурсы из Каталога ресурсов.
@param       AssetToCheckout         Ресурсы для извлечения.
@return      True, если операция завершается успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetsToCheckout `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:CheckoutLoadedAssets ``

## `` EditorAssetLibrary:ConsolidateAssets ``

Консолидирует ресурс, заменяя все ссылки/использования данных AssetsToConsolidate ссылками на AssetToConsolidateTo.
Можно использовать, если вы хотите заменить все ссылки на ресурсы единым ресурсом.
Функция в первую очередь пытается напрямую заменить все соответствующие ссылки в объектах, которые уже загружены и находятся в памяти.
После этого она удаляет AssetsToConsolidate, оставляя за объектом перенаправление на AssetToConsolidateTo.
@param       AssetToConsolidateTo    Ресурс, на который AssetsToConsolidate перенаправляет ссылки после завершения операции.
@param       AssetsToConsolidate             Все ссылки на эти ресурсы изменяются и ведут на AssetToConsolidateTo.
@note        Эта функция УДАЛЯЕТ все AssetsToConsolidate.
@note        Изменённые объекты сохраняются при успешном выполнении операции.
@return      True, если операция завершается успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetToConsolidateTo `` | `` UObject* `` | — | — |
| `` AssetsToConsolidate `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:ConsolidateAssets ``

## `` EditorAssetLibrary:DeleteAsset ``

Удалить пакет, в котором находятся динамические ресурсы. Будут удалены все динамические объекты, находящиеся в пакете.
Это принудительное удаление. При этом не проверяется наличие ссылок на ресурс на других уровнях, либо от других акторов.
Будут закрыты все редакторы ресурса, а также может быть очищен буфер транзакций (история отмен действий).
Функция попытается пометить файл как удалённый. Перед удалением ресурс будет загружен.
@param       AssetPathToDelete         Путь к ресурсу, который необходимо удалить.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPathToDelete `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:DeleteAsset ``

## `` EditorAssetLibrary:DeleteDirectory ``

Удалить пакеты в каталоге. Если каталог оказывается пустым, удалить каталог.
Это принудительное удаление. Функция не проверяет наличие ссылок на ресурсы на других уровнях, либо от других акторов.
Будут закрыты все редакторы ресурса, а также может быть очищен буфер транзакций (история отмен действий).
Функция попытается пометить файл как удалённый. Перед удалением ресурсы будут загружены.
Поиск всегда выполняется рекурсивно. Функция попытается удалить вложенные папки.
@param       DirectoryPath           Каталог, который будет помечен для удаления и удалён.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DirectoryPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:DeleteDirectory ``

## `` EditorAssetLibrary:DeleteLoadedAsset ``

Удаление уже загруженного ресурса из каталога ресурсов.
Это принудительное удаление. При этом не проверяется наличие ссылок на ресурс на других уровнях, либо от других акторов.
Будут закрыты все редакторы ресурса, а также может быть очищен буфер транзакций (история отмен действий).
Функция попытается пометить файл как удалённый.
@param       AssetToDelete                   Ресурс, который требуется удалить.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetToDelete `` | `` UObject* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:DeleteLoadedAsset ``

## `` EditorAssetLibrary:DeleteLoadedAssets ``

Удаление уже загруженных ресурсов из каталога ресурсов.
Это принудительное удаление. Функция не проверяет наличие ссылок на ресурсы на других уровнях, либо от других акторов.
Будут закрыты все редакторы ресурса, а также может быть очищен буфер транзакций (история отмен действий).
Функция попытается пометить файлы как удалённые.
@param       AssetsToDelete                   Ресурсы, которые требуется удалить.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetsToDelete `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:DeleteLoadedAssets ``

## `` EditorAssetLibrary:DoAssetsExist ``

Проверка существования ресурсов в проводнике.
@param       AssetPaths              Путь к ресурсам (не являющихся уровнем).
@return      Возвращает "true", если ресурсы существуют и действительны.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPaths `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:DoAssetsExist ``

## `` EditorAssetLibrary:DoesAssetExist ``

Проверка существования ресурса в проводнике.
@param       AssetPath               Путь к ресурсу (кроме уровней).
@return      Возвращает "true", если ресурс существует и действителен.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:DoesAssetExist ``

## `` EditorAssetLibrary:DoesDirectoryExist ``

Проверка существования каталога в проводнике.
@param       DirectoryPath           Длинный путь к каталогу.
@return       Возвращает "true", если каталог существует и действителен.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DirectoryPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:DoesDirectoryExist ``

## `` EditorAssetLibrary:DoesDirectoryHaveAssets ``

Проверить наличие ресурсов в каталоге.
@param       DirectoryPath           Длинный путь к каталогу.
@return      True при наличии ресурсов.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DirectoryPath `` | `` FString `` | — | — |
| `` bRecursive `` | `` bool `` | — | `` true `` |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:DoesDirectoryHaveAssets ``

## `` EditorAssetLibrary:DuplicateAsset ``

Копировать ресурс из Каталога ресурсов. Функция пытается извлечь файл. Перед копированием ресурс загружается.
@param       SourceAssetPath                 Путь к ресурсу, который нужно скопировать.
@param       DestinationAssetPath    Путь к скопированному ресурсу.
@return      Скопированный объект, если операция завершена успешно.

Результат — `` UObject* ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceAssetPath `` | `` FString `` | — | — |
| `` DestinationAssetPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:DuplicateAsset ``

## `` EditorAssetLibrary:DuplicateDirectory ``

Копировать ресурсы в папке из Каталога ресурсов.
Функция пытается извлечь файлы. Перед копированием ресурсы загружаются.
@param       SourceDirectoryPath                     Каталог ресурсов, которые необходимо скопировать.
@param       DestinationDirectoryPath        Каталог скопированного ресурса.
@return      True, если операция завершается успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceDirectoryPath `` | `` FString `` | — | — |
| `` DestinationDirectoryPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:DuplicateDirectory ``

## `` EditorAssetLibrary:DuplicateLoadedAsset ``

Копирование уже загруженного ресурса из Каталога ресурсов. Функция пытается извлечь файл.
@param       SourceAsset                             Ресурс, который нужно скопировать.
@param       DestinationAssetPath    Путь к скопированному ресурсу.
@return      Скопированный объект, если операция завершена успешно

Результат — `` UObject* ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceAsset `` | `` UObject* `` | — | — |
| `` DestinationAssetPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:DuplicateLoadedAsset ``

## `` EditorAssetLibrary:FindAssetData ``

Вернуть AssetData для ресурса, который затем можно будет использовать с более сложной библиотекой AssetRegistryHelpers.
@param       AssetPath       Путь к искомому ресурсу.
@return      Найденные данные AssetData.

Результат — `` FAssetData ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:FindAssetData ``

## `` EditorAssetLibrary:FindPackageReferencersForAsset ``

Найти ссылки пакета для ресурса. Будет выполняться поиск только слабых и сильных зависимостей.
Слабыми являются зависимости, которые необязательно загружать для используемого объекта.
Сильными являются зависимости, необходимые для корректного использования исходного ресурса, которые должны быть загружены одновременно.
Могут существовать другие ссылки. Ресурс может в данный момент использоваться в памяти другим ресурсом, редактором или кодом.
Зависимости пакета кэшируются вместе с ресурсом. Могут возникать ошибочные срабатывания, пока все ресурсы не будут загружены и заново сохранены.
@param       AssetPath                               Путь к искомому ресурсу (не являющемуся уровнем).
@param       bLoadAssetsToConfirm    Ресурс и ссылающиеся элементы будут загружены (если не являются уровнем) для подтверждения зависимостей.
@return      Путь к пакету ссылающихся элементов.

Результат — `` TArray<FString> ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |
| `` bLoadAssetsToConfirm `` | `` bool `` | — | `` false `` |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:FindPackageReferencersForAsset ``

## `` EditorAssetLibrary:GetMetadataTag ``

Получить значение, связанное с данным тегом метаданных загруженного ресурса.
@param       Object          Объект, из которого мы извлекаем метаданные.
@param       Tag                     Тег, используемый для поиска метаданных.
@return      Значение строки, связанное с тегом.

Результат — `` FString ``.

Категория — Editor Scripting | Metadata.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |
| `` Tag `` | `` FName `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:GetMetadataTag ``

## `` EditorAssetLibrary:GetMetadataTagValues ``

Получить все теги/значения из метаданных загруженного ресурса.
@param       Object          Объект, из которого мы извлекаем метаданные.
@return      Список всех тегов и значений.

Результат — `` TMap<FName,FString> ``.

Категория — Editor Scripting | Metadata.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:GetMetadataTagValues ``

## `` EditorAssetLibrary:GetPackageForObject ``

Возвращает пакет, содержащий объект

Результат — `` UPackage* ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:GetPackageForObject ``

## `` EditorAssetLibrary:GetPathNameForLoadedAsset ``

Вернуть действительное значение AssetPath для загруженного ресурса. Ресурс должен быть действительным в проводнике.
Аналогично GetPathName(). Формат пути: /Game/MyFolder/MyAsset.MyAsset
@param       LoadedAsset             Загруженный ресурс, существующий в проводнике.
@return      Если значение действительно, возвращает путь загруженного ресурса.

Результат — `` FString ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LoadedAsset `` | `` UObject* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:GetPathNameForLoadedAsset ``

## `` EditorAssetLibrary:GetProjectRootAssetDirectory ``

На практике все ресурсы проекта хранились в каталоге логических значений "/Game/".
При использовании плагинов или проектов UEFN необходимо оптимизировать повторное использование ресурсов, поэтому неоднозначный
каталог "/Game/" не подходит. Эта функция возвращает смысловое название проекта.

@return      Название текущего проекта в UEFN, в противном случае — /Game/ для .uprojects

Результат — `` FString ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:GetProjectRootAssetDirectory ``

## `` EditorAssetLibrary:GetTagValues ``

Получает все TagValues (из реестра ресурса), связанные с (незагруженным) ресурсом, в виде значения строки.
@param       AssetPath               Путь к ресурсу, который мы пытаемся найти.
@return      Список всех значений TagName и TagValue.

Результат — `` TMap<FName,FString> ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:GetTagValues ``

## `` EditorAssetLibrary:ListAssetByTagValue ``

Возвращает список всех ресурсов, имеющих пару «тег/значение».
@param TagName       Тег, связанный с запрошенными ресурсами.
@param TagValue      Значение, связанное с запрошенными ресурсами.
@return      Список найденных ресурсов.

Результат — `` TArray<FString> ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagName `` | `` FName `` | — | — |
| `` TagValue `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:ListAssetByTagValue ``

## `` EditorAssetLibrary:ListAssets ``

Возвращает список всех ресурсов, найденных в DirectoryPath.
@param       DirectoryPath           Путь к каталогу ресурса, от которого требуется получить список.
@param       bRecursive                      Поиск будет выполняться рекурсивно, во вложенных папках.
@param       bIncludeFolder          Результат будет включать имя папки.
@return      Список найденных ресурсов.

Результат — `` TArray<FString> ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DirectoryPath `` | `` FString `` | — | — |
| `` bRecursive `` | `` bool `` | — | `` true `` |
| `` bIncludeFolder `` | `` bool `` | — | `` false `` |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:ListAssets ``

## `` EditorAssetLibrary:LoadAsset ``

Загрузить ресурс из Каталога ресурсов. Подтверждает загрузку объекта и загружает его только при необходимости.
@param       AssetPath               Путь к ресурсу (кроме уровней).
@return      Найденный или загруженный ресурс.

Результат — `` UObject* ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:LoadAsset ``

## `` EditorAssetLibrary:LoadBlueprintClass ``

Загружает ресурс схемы из Каталога ресурсов и возвращает его сгенерированный класс. Подтверждает загрузку объекта и загружает его только при необходимости.
@param       AssetPath               Путь к ресурсу схемы.
@return      Найденный или загруженный класс.

Результат — `` UClass* ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:LoadBlueprintClass ``

## `` EditorAssetLibrary:MakeDirectory ``

Создать каталог на диске и в Каталоге ресурсов.
@param       DirectoryPath           Длинный путь к каталогу.
@return      True, если операция завершается успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DirectoryPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:MakeDirectory ``

## `` EditorAssetLibrary:RemoveMetadataTag ``

Удалить тег из метаданных загруженного ресурса.
@param       Object          Объект, из которого мы извлекаем метаданные.
@param       Tag                     Тег, который нужно удалить из метаданных.

Результат — `` void ``.

Категория — Editor Scripting | Metadata.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |
| `` Tag `` | `` FName `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:RemoveMetadataTag ``

## `` EditorAssetLibrary:RenameAsset ``

Переименовать ресурс из каталога ресурсов. Эквивалентно операции перемещения.
Функция пытается извлечь файл. Перед переименованием ресурс будет загружен.
@param       SourceAssetPath                 Путь к ресурсу, который нужно скопировать.
@param       DestinationAssetPath    Путь к переименованному ресурсу.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceAssetPath `` | `` FString `` | — | — |
| `` DestinationAssetPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:RenameAsset ``

## `` EditorAssetLibrary:RenameDirectory ``

Переименовать ресурсы из каталога ресурсов, находящиеся в папке.
Эквивалентно операции перемещения. Функция пытается извлечь файлы. Перед переименованием ресурсы будут загружены.
@param       SourceDirectoryPath                     Каталог ресурсов, от которых выполняется переименование.
@param       DestinationDirectoryPath        Каталог переименованного ресурса.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceDirectoryPath `` | `` FString `` | — | — |
| `` DestinationDirectoryPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:RenameDirectory ``

## `` EditorAssetLibrary:RenameLoadedAsset ``

Переименование уже загруженного ресурса из каталога ресурсов.
Эквивалентно операции перемещения. Функция пытается извлечь файлы.
@param       SourceAsset                             Ресурс, который нужно скопировать.
@param       DestinationAssetPath    Путь к скопированному ресурсу.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceAsset `` | `` UObject* `` | — | — |
| `` DestinationAssetPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:RenameLoadedAsset ``

## `` EditorAssetLibrary:SaveAsset ``

Сохранить пакеты, в которых находятся ресурсы. Будут сохранены все динамические объекты, находящиеся в пакете.
Функция пытается сначала извлечь файл. Перед сохранением ресурс будет загружен.
@param       AssetsToSave            Путь к ресурсу, который необходимо сохранить.
@param       bOnlyIfIsDirty          Извлекать и сохранять ресурс, только если он не скомпилирован.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetToSave `` | `` FString `` | — | — |
| `` bOnlyIfIsDirty `` | `` bool `` | — | `` true `` |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:SaveAsset ``

## `` EditorAssetLibrary:SaveDirectory ``

Сохранить пакеты, в которых находятся динамические ресурсы, в каталоге. Будут сохранены все объекты, находящиеся в каталоге.
Функция пытается сначала извлечь файл. Перед сохранением ресурсы будут загружены.
@param       DirectoryPath           Каталог, который будет извлечён и сохранён.
@param       bOnlyIfIsDirty          Извлекает только нескомпилированный ресурс.
@param       bRecursive                      Поиск будет выполняться рекурсивно и ресурсы будут сохранены во вложенных папках.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DirectoryPath `` | `` FString `` | — | — |
| `` bOnlyIfIsDirty `` | `` bool `` | — | `` true `` |
| `` bRecursive `` | `` bool `` | — | `` true `` |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:SaveDirectory ``

## `` EditorAssetLibrary:SaveLoadedAsset ``

Сохранить пакеты, в которых находятся ресурсы. Будут сохранены все динамические объекты, находящиеся в пакете. Функция пытается извлечь файл.
@param       AssetToSave                     Ресурс, который требуется сохранить.
@param       bOnlyIfIsDirty          Извлекает только нескомпилированный ресурс.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetToSave `` | `` UObject* `` | — | — |
| `` bOnlyIfIsDirty `` | `` bool `` | — | `` true `` |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:SaveLoadedAsset ``

## `` EditorAssetLibrary:SaveLoadedAssets ``

Сохранить пакеты, в которых находятся ресурсы. Будут сохранены все динамические объекты, находящиеся в пакете. Функция пытается извлечь файлы.
@param       AssetsToSave                     Ресурсы, которые требуется сохранить.
@param       bOnlyIfIsDirty          Извлекает только нескомпилированный ресурс.
@return      true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Asset.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetsToSave `` | `` TArray<UObject*> `` | out, reference, const | — |
| `` bOnlyIfIsDirty `` | `` bool `` | — | `` true `` |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:SaveLoadedAssets ``

## `` EditorAssetLibrary:SetMetadataTag ``

Задать значение, связанное с данным тегом метаданных загруженного ресурса.
@param       Object          Объект, из которого мы извлекаем метаданные.
@param       Tag                     Тег, используемый для задания метаданных.
@param       Value           Значение строки, связанное с тегом.

Результат — `` void ``.

Категория — Editor Scripting | Metadata.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |
| `` Tag `` | `` FName `` | — | — |
| `` Value `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:SetMetadataTag ``

## `` EditorAssetLibrary:SyncBrowserToObjects ``

Открыть и выбрать связанный ресурс в последнем использованном "Каталоге ресурсов" (вызвав при необходимости)
Это асинхронная операция, которая может занять несколько кадров для обработки запроса
@param       AssetPaths      Список путей к ресурсам для синхронизации в "Каталоге ресурсов"

Результат — `` void ``.

Категория — Editor Scripting | Content Browser.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPaths `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/EditorScriptingUtilities.EditorAssetLibrary:SyncBrowserToObjects ``

## `` EditorDialogLibrary:ShowMessage ``

Открывает модальное диалоговое окно с указанным сообщением. При работе в автоматическом режиме функция немедленно
возвращает значение, указанное в DefaultValue. Если функция не работает в автоматическом режиме, выполнение будет заблокировано
до тех пор, пока пользователь не примет решение. Как только решение будет принято, возвращает выбранный пользователем вариант.
@param Title                 Заголовок созданного диалогового окна.
@param Message               Текст отображаемого сообщения.
@param MessageType   Указывает кнопки, которые должны быть в диалоговом окне.
@param DefaultValue  Если приложение работает в автоматическом режиме, функция сделает запись в журнале и вернёт DefaultValue.
@param MessageCategory категория сообщения (влияет на отображаемый значок)
@return Возвращает результат решения пользователя, либо DefaultValue (для автоматического режима).

Результат — `` TEnumAsByte<EAppReturnType::Type> ``.

Категория — Editor Scripting | Message Dialog.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Title `` | `` FText `` | out, reference, const | — |
| `` Message `` | `` FText `` | out, reference, const | — |
| `` MessageType `` | `` TEnumAsByte<EAppMsgType::Type> `` | — | — |
| `` DefaultValue `` | `` TEnumAsByte<EAppReturnType::Type> `` | — | `` Type::No `` |
| `` MessageCategory `` | `` EAppMsgCategory `` | — | `` Warning `` |

`` /Script/EditorScriptingUtilities.EditorDialogLibrary:ShowMessage ``

## `` EditorDialogLibrary:ShowObjectDetailsView ``

Открывает модальное диалоговое окно, содержащее подробные сведения для проверки/изменения UObject.
@param Title                 Имя созданного диалогового окна.
@param InOutObject   Экземпляр объекта ClassOfObject для просмотра.
@param Options               Опциональные настройки для персонализации отображения подробных сведений.
@return Возвращает результат решения пользователя, "true"=Ok, "false"=Отмена, либо "false", если решение принято автоматически.

Результат — `` bool ``.

Категория — Editor Scripting | Object Dialog.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Title `` | `` FText `` | out, reference, const | — |
| `` InOutObject `` | `` UObject* `` | — | — |
| `` Options `` | `` FEditorDialogLibraryObjectDetailsViewOptions `` | out, reference, const | `` () `` |

`` /Script/EditorScriptingUtilities.EditorDialogLibrary:ShowObjectDetailsView ``

## `` EditorDialogLibrary:ShowObjectsDetailsView ``

Открывает модальное диалоговое окно, содержащее подробные сведения для проверки/изменения нескольких UObject.
@param Title                 Имя созданного диалогового окна.
@param InOutObjects  Массив экземпляров объекта для просмотра.
@param Options               Опциональные настройки для персонализации отображения подробных сведений.
@return Возвращает результат решения пользователя, "true"=Ok, "false"=Отмена, либо "false", если решение принято автоматически.

Результат — `` bool ``.

Категория — Editor Scripting | Objects Dialog.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Title `` | `` FText `` | out, reference, const | — |
| `` InOutObjects `` | `` TArray<UObject*> `` | out, reference, const | — |
| `` Options `` | `` FEditorDialogLibraryObjectDetailsViewOptions `` | out, reference, const | `` () `` |

`` /Script/EditorScriptingUtilities.EditorDialogLibrary:ShowObjectsDetailsView ``

## `` EditorDialogLibrary:ShowSuppressableWarningDialog ``

Открывает модальное окно предупреждения с возможностью подавления. При подавлении возвращает значение по умолчанию.
@param Title                 Имя созданного диалогового окна.
@param Message               Текст отображаемого сообщения.
@param InIniSettingName                               Имя записи в файле INI, в которой хранится состояние флажка "Отключить это предупреждение".
@param InIniSettingFileNameOverride   Имя файла INI, в котором хранится состояние флага InIniSettingName (по умолчанию GEditorPerProjectIni)
@param bDefaultValue                                  Если сообщение подавляется, функция сделает запись в журнале и вернёт DefaultValue.
@return Возвращает результат решения пользователя, либо DefaultValue, если решение принимается автоматически.

Результат — `` bool ``.

Категория — Editor Scripting | Supressable Warning Dialog.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Title `` | `` FText `` | out, reference, const | — |
| `` Message `` | `` FText `` | out, reference, const | — |
| `` InIniSettingName `` | `` FString `` | — | — |
| `` InIniSettingFileNameOverride `` | `` FString `` | — | — |
| `` bDefaultValue `` | `` bool `` | — | `` true `` |

`` /Script/EditorScriptingUtilities.EditorDialogLibrary:ShowSuppressableWarningDialog ``

## `` EditorFilterLibrary:ByActorLabel ``

Фильтрация массива с учётом метки актора (которая отображается в редакторе).
@param       TargetArray             Массив актора для фильтрации. Массив не изменится.
@param       NameSubString   Текст метки актора.
@param       FilterType              Определяет включение в состав элемента массива, если он отвечает условию.
@param       StringMatch             Содержит NameSubString, ИЛИ совпадает с подстановочными символами *?, ИЛИ имеет в точности то же самое значение.
@param       bIgnoreCase             Устанавливает опции чувствительности к регистру для сравнений строк.
@return      Возвращает отфильтрованный список.

Результат — `` TArray<AActor*> ``.

Категория — Editor Scripting | Utilities | Filter.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetArray `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` NameSubString `` | `` FString `` | — | — |
| `` StringMatch `` | `` EEditorScriptingStringMatchType `` | — | `` Contains `` |
| `` FilterType `` | `` EEditorScriptingFilterType `` | — | `` Include `` |
| `` bIgnoreCase `` | `` bool `` | — | `` true `` |

`` /Script/EditorScriptingUtilities.EditorFilterLibrary:ByActorLabel ``

## `` EditorFilterLibrary:ByActorTag ``

Отфильтровать массив по тегу, который содержит актор
@param       TargetArray             Массив акторов для фильтрации. Массив не изменится.
@param       Tag                             Точное название тега, который содержит актор.
@param       FilterType              Должен ли включать в себя элемент массива, если он отвечает условию.
@return      Отфильтрованный список.

Результат — `` TArray<AActor*> ``.

Категория — Editor Scripting | Utilities | Filter.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetArray `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` Tag `` | `` FName `` | — | — |
| `` FilterType `` | `` EEditorScriptingFilterType `` | — | `` Include `` |

`` /Script/EditorScriptingUtilities.EditorFilterLibrary:ByActorTag ``

## `` EditorFilterLibrary:ByClass ``

Фильтровать массив на основе класса объекта.
@param       TargetArray             Массив объекта для фильтрации. Массив не изменится.
@param       ObjectClass             Класс объекта.
@param       FilterType              Должен ли включать в себя элемент массива, если он отвечает условию.
@return      Отфильтрованный список.

Результат — `` TArray<UObject*> ``.

Категория — Editor Scripting | Utilities | Filter.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetArray `` | `` TArray<UObject*> `` | out, reference, const | — |
| `` ObjectClass `` | `` TSubclassOf<UObject> `` | — | — |
| `` FilterType `` | `` EEditorScriptingFilterType `` | — | `` Include `` |

`` /Script/EditorScriptingUtilities.EditorFilterLibrary:ByClass ``

## `` EditorFilterLibrary:ByIDName ``

Фильтрация массива с учётом идентификатора объекта.
@param       TargetArray             Массив объекта для фильтрации. Массив не изменится.
@param       NameSubString   Текст идентификатора объекта.
@param       FilterType              Определяет включение в состав элемента массива, если он отвечает условию.
@param       StringMatch             Содержит NameSubString, ИЛИ совпадает с подстановочными символами *?, ИЛИ имеет в точности то же самое значение.
@return      Возвращает отфильтрованный список.

Результат — `` TArray<UObject*> ``.

Категория — Editor Scripting | Utilities | Filter.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetArray `` | `` TArray<UObject*> `` | out, reference, const | — |
| `` NameSubString `` | `` FString `` | — | — |
| `` StringMatch `` | `` EEditorScriptingStringMatchType `` | — | `` Contains `` |
| `` FilterType `` | `` EEditorScriptingFilterType `` | — | `` Include `` |

`` /Script/EditorScriptingUtilities.EditorFilterLibrary:ByIDName ``

## `` EditorFilterLibrary:ByLayer ``

Отфильтровать массив по слою, к которому принадлежит актор.
@param       TargetArray             Массив акторов для фильтрации. Массив не изменится.
@param       LayerName               Точное название слоя, к которому принадлежит актор.
@param       FilterType              Должен ли включать в себя элемент массива, если он отвечает условию.
@return      Отфильтрованный список.

Результат — `` TArray<AActor*> ``.

Категория — Editor Scripting | Utilities | Filter.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetArray `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` LayerName `` | `` FName `` | — | — |
| `` FilterType `` | `` EEditorScriptingFilterType `` | — | `` Include `` |

`` /Script/EditorScriptingUtilities.EditorFilterLibrary:ByLayer ``

## `` EditorFilterLibrary:ByLevelName ``

Отфильтровать массив по уровню, к которому принадлежит актор.
@param       TargetArray             Массив акторов для фильтрации. Массив не изменится.
@param       LevelName               Наименование уровня, к которому принадлежит актор (то же, что и в ContentBrowser).
@param       FilterType              Должен ли включать в себя элемент массива, если он отвечает условию.
@return      Отфильтрованный список.

Результат — `` TArray<AActor*> ``.

Категория — Editor Scripting | Utilities | Filter.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetArray `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` LevelName `` | `` FName `` | — | — |
| `` FilterType `` | `` EEditorScriptingFilterType `` | — | `` Include `` |

`` /Script/EditorScriptingUtilities.EditorFilterLibrary:ByLevelName ``

## `` EditorFilterLibrary:BySelection ``

Фильтровать массив на основе выбора объекта.
@param       TargetArray             Массив объекта для фильтрации. Массив не изменится.
@param       FilterType              Должен ли включать в себя элемент массива, если он отвечает условию.
@return      Отфильтрованный список.

Результат — `` TArray<AActor*> ``.

Категория — Editor Scripting | Utilities | Filter.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetArray `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` FilterType `` | `` EEditorScriptingFilterType `` | — | `` Include `` |

`` /Script/EditorScriptingUtilities.EditorFilterLibrary:BySelection ``

## `` EditorLevelLibrary:ClearActorSelectionSet ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:ClearActorSelectionSet ``

## `` EditorLevelLibrary:ConvertActors ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<AActor*> ``.

Категория — Editor Scripting | Dataprep.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` ActorClass `` | `` TSubclassOf<AActor> `` | — | — |
| `` StaticMeshPackagePath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:ConvertActors ``

## `` EditorLevelLibrary:CreateProxyMeshActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Dataprep.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorsToMerge `` | `` TArray<AStaticMeshActor*> `` | out, reference, const | — |
| `` MergeOptions `` | `` FCreateProxyMeshActorOptions `` | out, reference, const | — |
| `` OutMergedActor `` | `` AStaticMeshActor* `` | out | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:CreateProxyMeshActor ``

## `` EditorLevelLibrary:DestroyActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorToDestroy `` | `` AActor* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:DestroyActor ``

## `` EditorLevelLibrary:EditorEndPlay ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:EditorEndPlay ``

## `` EditorLevelLibrary:EditorInvalidateViewports ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:EditorInvalidateViewports ``

## `` EditorLevelLibrary:EditorPlaySimulate ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:EditorPlaySimulate ``

## `` EditorLevelLibrary:EditorSetGameView ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bGameView `` | `` bool `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:EditorSetGameView ``

## `` EditorLevelLibrary:EjectPilotLevelActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:EjectPilotLevelActor ``

## `` EditorLevelLibrary:GetActorReference ``

В метаданных движка назначение этой функции не описано.

Результат — `` AActor* ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PathToActor `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:GetActorReference ``

## `` EditorLevelLibrary:GetAllLevelActors ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<AActor*> ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:GetAllLevelActors ``

## `` EditorLevelLibrary:GetAllLevelActorsComponents ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UActorComponent*> ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:GetAllLevelActorsComponents ``

## `` EditorLevelLibrary:GetEditorWorld ``

В метаданных движка назначение этой функции не описано.

Результат — `` UWorld* ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:GetEditorWorld ``

## `` EditorLevelLibrary:GetGameWorld ``

В метаданных движка назначение этой функции не описано.

Результат — `` UWorld* ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:GetGameWorld ``

## `` EditorLevelLibrary:GetLevelViewportCameraInfo ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CameraLocation `` | `` FVector `` | out | — |
| `` CameraRotation `` | `` FRotator `` | out | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:GetLevelViewportCameraInfo ``

## `` EditorLevelLibrary:GetPIEWorlds ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UWorld*> ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIncludeDedicatedServer `` | `` bool `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:GetPIEWorlds ``

## `` EditorLevelLibrary:GetSelectedLevelActors ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<AActor*> ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:GetSelectedLevelActors ``

## `` EditorLevelLibrary:JoinStaticMeshActors ``

В метаданных движка назначение этой функции не описано.

Результат — `` AActor* ``.

Категория — Editor Scripting | Dataprep.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorsToJoin `` | `` TArray<AStaticMeshActor*> `` | out, reference, const | — |
| `` JoinOptions `` | `` FJoinStaticMeshActorsOptions `` | out, reference, const | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:JoinStaticMeshActors ``

## `` EditorLevelLibrary:LoadLevel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:LoadLevel ``

## `` EditorLevelLibrary:MergeStaticMeshActors ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Dataprep.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorsToMerge `` | `` TArray<AStaticMeshActor*> `` | out, reference, const | — |
| `` MergeOptions `` | `` FMergeStaticMeshActorsOptions `` | out, reference, const | — |
| `` OutMergedActor `` | `` AStaticMeshActor* `` | out | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:MergeStaticMeshActors ``

## `` EditorLevelLibrary:NewLevel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:NewLevel ``

## `` EditorLevelLibrary:NewLevelFromTemplate ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |
| `` TemplateAssetPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:NewLevelFromTemplate ``

## `` EditorLevelLibrary:PilotLevelActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorToPilot `` | `` AActor* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:PilotLevelActor ``

## `` EditorLevelLibrary:ReplaceMeshComponentsMaterials ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Dataprep.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshComponents `` | `` TArray<UMeshComponent*> `` | out, reference, const | — |
| `` MaterialToBeReplaced `` | `` UMaterialInterface* `` | — | — |
| `` NewMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:ReplaceMeshComponentsMaterials ``

## `` EditorLevelLibrary:ReplaceMeshComponentsMaterialsOnActors ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Dataprep.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` MaterialToBeReplaced `` | `` UMaterialInterface* `` | — | — |
| `` NewMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:ReplaceMeshComponentsMaterialsOnActors ``

## `` EditorLevelLibrary:ReplaceMeshComponentsMeshes ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Dataprep.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeshComponents `` | `` TArray<UStaticMeshComponent*> `` | out, reference, const | — |
| `` MeshToBeReplaced `` | `` UStaticMesh* `` | — | — |
| `` NewMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:ReplaceMeshComponentsMeshes ``

## `` EditorLevelLibrary:ReplaceMeshComponentsMeshesOnActors ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Dataprep.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` MeshToBeReplaced `` | `` UStaticMesh* `` | — | — |
| `` NewMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:ReplaceMeshComponentsMeshesOnActors ``

## `` EditorLevelLibrary:ReplaceSelectedActors ``

Заменяет выбранные акторы тем же количеством акторов другого типа, используя указанную фабрику для создания новых акторов
Учтите, что из старых акторов копируются только параметры переноса (Location), вращения (Rotation), масштаба отрисовки (Drawscale), масштаба отрисовки в трёхмерном виде (Drawscale3D), тега (Tag) и группы (Group)

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetPath `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:ReplaceSelectedActors ``

## `` EditorLevelLibrary:SaveAllDirtyLevels ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:SaveAllDirtyLevels ``

## `` EditorLevelLibrary:SaveCurrentLevel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:SaveCurrentLevel ``

## `` EditorLevelLibrary:SelectNothing ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:SelectNothing ``

## `` EditorLevelLibrary:SetActorSelectionState ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` bShouldBeSelected `` | `` bool `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:SetActorSelectionState ``

## `` EditorLevelLibrary:SetCurrentLevelByName ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelName `` | `` FName `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:SetCurrentLevelByName ``

## `` EditorLevelLibrary:SetLevelViewportCameraInfo ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CameraLocation `` | `` FVector `` | — | — |
| `` CameraRotation `` | `` FRotator `` | — | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:SetLevelViewportCameraInfo ``

## `` EditorLevelLibrary:SetSelectedLevelActors ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorsToSelect `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:SetSelectedLevelActors ``

## `` EditorLevelLibrary:SpawnActorFromClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` AActor* ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorClass `` | `` TSubclassOf<AActor> `` | — | — |
| `` Location `` | `` FVector `` | — | — |
| `` Rotation `` | `` FRotator `` | — | — |
| `` bTransient `` | `` bool `` | — | `` false `` |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:SpawnActorFromClass ``

## `` EditorLevelLibrary:SpawnActorFromObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` AActor* ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectToUse `` | `` UObject* `` | — | — |
| `` Location `` | `` FVector `` | — | — |
| `` Rotation `` | `` FRotator `` | — | — |
| `` bTransient `` | `` bool `` | — | `` false `` |

`` /Script/EditorScriptingUtilities.EditorLevelLibrary:SpawnActorFromObject ``

## `` EditorSkeletalMeshLibrary:CreatePhysicsAsset ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPhysicsAsset* ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorSkeletalMeshLibrary:CreatePhysicsAsset ``

## `` EditorSkeletalMeshLibrary:GetLODCount ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorSkeletalMeshLibrary:GetLODCount ``

## `` EditorSkeletalMeshLibrary:GetLodBuildSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | const | — |
| `` LodIndex `` | `` int32 `` | const | — |
| `` OutBuildOptions `` | `` FSkeletalMeshBuildSettings `` | out | — |

`` /Script/EditorScriptingUtilities.EditorSkeletalMeshLibrary:GetLodBuildSettings ``

## `` EditorSkeletalMeshLibrary:GetNumVerts ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |

`` /Script/EditorScriptingUtilities.EditorSkeletalMeshLibrary:GetNumVerts ``

## `` EditorSkeletalMeshLibrary:ImportLOD ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseMesh `` | `` USkeletalMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | const | — |
| `` SourceFilename `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorSkeletalMeshLibrary:ImportLOD ``

## `` EditorSkeletalMeshLibrary:RegenerateLOD ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` NewLODCount `` | `` int32 `` | — | `` 0 `` |
| `` bRegenerateEvenIfImported `` | `` bool `` | — | `` false `` |
| `` bGenerateBaseLOD `` | `` bool `` | — | `` false `` |

`` /Script/EditorScriptingUtilities.EditorSkeletalMeshLibrary:RegenerateLOD ``

## `` EditorSkeletalMeshLibrary:ReimportAllCustomLODs ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorSkeletalMeshLibrary:ReimportAllCustomLODs ``

## `` EditorSkeletalMeshLibrary:RemoveLODs ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` ToRemoveLODs `` | `` TArray<int32> `` | — | — |

`` /Script/EditorScriptingUtilities.EditorSkeletalMeshLibrary:RemoveLODs ``

## `` EditorSkeletalMeshLibrary:RenameSocket ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` OldName `` | `` FName `` | — | — |
| `` NewName `` | `` FName `` | — | — |

`` /Script/EditorScriptingUtilities.EditorSkeletalMeshLibrary:RenameSocket ``

## `` EditorSkeletalMeshLibrary:SetLodBuildSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | const | — |
| `` BuildOptions `` | `` FSkeletalMeshBuildSettings `` | out, reference, const | — |

`` /Script/EditorScriptingUtilities.EditorSkeletalMeshLibrary:SetLodBuildSettings ``

## `` EditorSkeletalMeshLibrary:StripLODGeometry ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | SkeletalMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | const | — |
| `` TextureMask `` | `` UTexture2D* `` | — | — |
| `` Threshold `` | `` float `` | const | — |

`` /Script/EditorScriptingUtilities.EditorSkeletalMeshLibrary:StripLODGeometry ``

## `` EditorStaticMeshLibrary:AddSimpleCollisions ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` ShapeType `` | `` EScriptCollisionShapeType `` | const | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:AddSimpleCollisions ``

## `` EditorStaticMeshLibrary:AddSimpleCollisionsWithNotification ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` ShapeType `` | `` EScriptCollisionShapeType `` | const | — |
| `` bApplyChanges `` | `` bool `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:AddSimpleCollisionsWithNotification ``

## `` EditorStaticMeshLibrary:AddUVChannel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:AddUVChannel ``

## `` EditorStaticMeshLibrary:BulkSetConvexDecompositionCollisions ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMeshes `` | `` TArray<UStaticMesh*> `` | out, reference, const | — |
| `` HullCount `` | `` int32 `` | — | — |
| `` MaxHullVerts `` | `` int32 `` | — | — |
| `` HullPrecision `` | `` int32 `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:BulkSetConvexDecompositionCollisions ``

## `` EditorStaticMeshLibrary:BulkSetConvexDecompositionCollisionsWithNotification ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMeshes `` | `` TArray<UStaticMesh*> `` | out, reference, const | — |
| `` HullCount `` | `` int32 `` | — | — |
| `` MaxHullVerts `` | `` int32 `` | — | — |
| `` HullPrecision `` | `` int32 `` | — | — |
| `` bApplyChanges `` | `` bool `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:BulkSetConvexDecompositionCollisionsWithNotification ``

## `` EditorStaticMeshLibrary:EnableSectionCastShadow ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` bCastShadow `` | `` bool `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:EnableSectionCastShadow ``

## `` EditorStaticMeshLibrary:EnableSectionCollision ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` bCollisionEnabled `` | `` bool `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:EnableSectionCollision ``

## `` EditorStaticMeshLibrary:GenerateBoxUVChannel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` UVChannelIndex `` | `` int32 `` | — | — |
| `` Position `` | `` FVector `` | out, reference, const | — |
| `` Orientation `` | `` FRotator `` | out, reference, const | — |
| `` Size `` | `` FVector `` | out, reference, const | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:GenerateBoxUVChannel ``

## `` EditorStaticMeshLibrary:GenerateCylindricalUVChannel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` UVChannelIndex `` | `` int32 `` | — | — |
| `` Position `` | `` FVector `` | out, reference, const | — |
| `` Orientation `` | `` FRotator `` | out, reference, const | — |
| `` Tiling `` | `` FVector2D `` | out, reference, const | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:GenerateCylindricalUVChannel ``

## `` EditorStaticMeshLibrary:GeneratePlanarUVChannel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` UVChannelIndex `` | `` int32 `` | — | — |
| `` Position `` | `` FVector `` | out, reference, const | — |
| `` Orientation `` | `` FRotator `` | out, reference, const | — |
| `` Tiling `` | `` FVector2D `` | out, reference, const | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:GeneratePlanarUVChannel ``

## `` EditorStaticMeshLibrary:GetCollisionComplexity ``

В метаданных движка назначение этой функции не описано.

Результат — `` TEnumAsByte<ECollisionTraceFlag> ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:GetCollisionComplexity ``

## `` EditorStaticMeshLibrary:GetConvexCollisionCount ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:GetConvexCollisionCount ``

## `` EditorStaticMeshLibrary:GetLodBuildSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |
| `` LodIndex `` | `` int32 `` | const | — |
| `` OutBuildOptions `` | `` FMeshBuildSettings `` | out | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:GetLodBuildSettings ``

## `` EditorStaticMeshLibrary:GetLodCount ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:GetLodCount ``

## `` EditorStaticMeshLibrary:GetLodReductionSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | const | — |
| `` LodIndex `` | `` int32 `` | const | — |
| `` OutReductionOptions `` | `` FMeshReductionSettings `` | out | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:GetLodReductionSettings ``

## `` EditorStaticMeshLibrary:GetLodScreenSizes ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<float> ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:GetLodScreenSizes ``

## `` EditorStaticMeshLibrary:GetNumUVChannels ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:GetNumUVChannels ``

## `` EditorStaticMeshLibrary:GetNumberMaterials ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:GetNumberMaterials ``

## `` EditorStaticMeshLibrary:GetNumberVerts ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:GetNumberVerts ``

## `` EditorStaticMeshLibrary:GetSimpleCollisionCount ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:GetSimpleCollisionCount ``

## `` EditorStaticMeshLibrary:HasInstanceVertexColors ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMeshComponent `` | `` UStaticMeshComponent* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:HasInstanceVertexColors ``

## `` EditorStaticMeshLibrary:HasVertexColors ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:HasVertexColors ``

## `` EditorStaticMeshLibrary:ImportLOD ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseStaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | const | — |
| `` SourceFilename `` | `` FString `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:ImportLOD ``

## `` EditorStaticMeshLibrary:InsertUVChannel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` UVChannelIndex `` | `` int32 `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:InsertUVChannel ``

## `` EditorStaticMeshLibrary:IsSectionCollisionEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:IsSectionCollisionEnabled ``

## `` EditorStaticMeshLibrary:ReimportAllCustomLODs ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:ReimportAllCustomLODs ``

## `` EditorStaticMeshLibrary:RemoveCollisions ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:RemoveCollisions ``

## `` EditorStaticMeshLibrary:RemoveCollisionsWithNotification ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` bApplyChanges `` | `` bool `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:RemoveCollisionsWithNotification ``

## `` EditorStaticMeshLibrary:RemoveLods ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:RemoveLods ``

## `` EditorStaticMeshLibrary:RemoveUVChannel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LODIndex `` | `` int32 `` | — | — |
| `` UVChannelIndex `` | `` int32 `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:RemoveUVChannel ``

## `` EditorStaticMeshLibrary:SetAllowCPUAccess ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` bAllowCPUAccess `` | `` bool `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:SetAllowCPUAccess ``

## `` EditorStaticMeshLibrary:SetConvexDecompositionCollisions ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` HullCount `` | `` int32 `` | — | — |
| `` MaxHullVerts `` | `` int32 `` | — | — |
| `` HullPrecision `` | `` int32 `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:SetConvexDecompositionCollisions ``

## `` EditorStaticMeshLibrary:SetConvexDecompositionCollisionsWithNotification ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` HullCount `` | `` int32 `` | — | — |
| `` MaxHullVerts `` | `` int32 `` | — | — |
| `` HullPrecision `` | `` int32 `` | — | — |
| `` bApplyChanges `` | `` bool `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:SetConvexDecompositionCollisionsWithNotification ``

## `` EditorStaticMeshLibrary:SetGenerateLightmapUVs ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` bGenerateLightmapUVs `` | `` bool `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:SetGenerateLightmapUVs ``

## `` EditorStaticMeshLibrary:SetLodBuildSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | const | — |
| `` BuildOptions `` | `` FMeshBuildSettings `` | out, reference, const | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:SetLodBuildSettings ``

## `` EditorStaticMeshLibrary:SetLodFromStaticMesh ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DestinationStaticMesh `` | `` UStaticMesh* `` | — | — |
| `` DestinationLodIndex `` | `` int32 `` | — | — |
| `` SourceStaticMesh `` | `` UStaticMesh* `` | — | — |
| `` SourceLodIndex `` | `` int32 `` | — | — |
| `` bReuseExistingMaterialSlots `` | `` bool `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:SetLodFromStaticMesh ``

## `` EditorStaticMeshLibrary:SetLodReductionSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | const | — |
| `` ReductionOptions `` | `` FMeshReductionSettings `` | out, reference, const | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:SetLodReductionSettings ``

## `` EditorStaticMeshLibrary:SetLods ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` ReductionOptions `` | `` FStaticMeshReductionOptions `` | out, reference, const | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:SetLods ``

## `` EditorStaticMeshLibrary:SetLodsWithNotification ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Editor Scripting | StaticMesh.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StaticMesh `` | `` UStaticMesh* `` | — | — |
| `` ReductionOptions `` | `` FStaticMeshReductionOptions `` | out, reference, const | — |
| `` bApplyChanges `` | `` bool `` | — | — |

`` /Script/EditorScriptingUtilities.EditorStaticMeshLibrary:SetLodsWithNotification ``

