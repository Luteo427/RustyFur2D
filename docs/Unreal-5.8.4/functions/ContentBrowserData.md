# ContentBrowserData

[Все модули](README.md)

## `` ContentBrowserDataSubsystem:ActivateAllDataSources ``

Активировать все доступные источники данных.

Результат — `` void ``.

Категория — ContentBrowser.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ContentBrowserData.ContentBrowserDataSubsystem:ActivateAllDataSources ``

## `` ContentBrowserDataSubsystem:ActivateDataSource ``

Попытка активировать все именованные источники данных.
@return Значение true, если источник данных был доступен, но не активирован, если нет — false.

Результат — `` bool ``.

Категория — ContentBrowser.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |

`` /Script/ContentBrowserData.ContentBrowserDataSubsystem:ActivateDataSource ``

## `` ContentBrowserDataSubsystem:DeactivateAllDataSources ``

Деактивировать все активные источники данных.

Результат — `` void ``.

Категория — ContentBrowser.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ContentBrowserData.ContentBrowserDataSubsystem:DeactivateAllDataSources ``

## `` ContentBrowserDataSubsystem:DeactivateDataSource ``

Попытка деактивировать все именованные источники данных.
@return Значение true, если источник данных был доступен и активирован, если нет — false.

Результат — `` bool ``.

Категория — ContentBrowser.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |

`` /Script/ContentBrowserData.ContentBrowserDataSubsystem:DeactivateDataSource ``

## `` ContentBrowserDataSubsystem:GetActiveDataSources ``

Получить список всех активных источников данных.

Результат — `` TArray<FName> ``.

Категория — ContentBrowser.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ContentBrowserData.ContentBrowserDataSubsystem:GetActiveDataSources ``

## `` ContentBrowserDataSubsystem:GetAvailableDataSources ``

Получить список всех доступных источников данных.

Результат — `` TArray<FName> ``.

Категория — ContentBrowser.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ContentBrowserData.ContentBrowserDataSubsystem:GetAvailableDataSources ``

## `` ContentBrowserDataSubsystem:GetItemAtPath ``

Получить первый элемент (папку или файл), существующий по данному виртуальному пути.

Результат — `` FContentBrowserItem ``.

Категория — ContentBrowser.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPath `` | `` FName `` | const | — |
| `` InItemTypeFilter `` | `` EContentBrowserItemTypeFilter `` | const | — |

`` /Script/ContentBrowserData.ContentBrowserDataSubsystem:GetItemAtPath ``

## `` ContentBrowserDataSubsystem:GetItemsAtPath ``

Получить элементы (папки или файлы), существующие по данному виртуальному пути.
@note У нескольких элементов может быть одинаковый виртуальный путь, если они относятся к разным типам или получены из разных источников данных.

Результат — `` TArray<FContentBrowserItem> ``.

Категория — ContentBrowser.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPath `` | `` FName `` | const | — |
| `` InItemTypeFilter `` | `` EContentBrowserItemTypeFilter `` | const | — |

`` /Script/ContentBrowserData.ContentBrowserDataSubsystem:GetItemsAtPath ``

## `` ContentBrowserDataSubsystem:GetItemsUnderPath ``

Получить элементы (папки или файлы), существующие ниже данного виртуального пути.

Результат — `` TArray<FContentBrowserItem> ``.

Категория — ContentBrowser.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPath `` | `` FName `` | const | — |
| `` InFilter `` | `` FContentBrowserDataFilter `` | out, reference, const | — |

`` /Script/ContentBrowserData.ContentBrowserDataSubsystem:GetItemsUnderPath ``

## `` ContentBrowserItemLibrary:GetDisplayName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FText ``.

Категория — ContentBrowser.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Item `` | `` FContentBrowserItem `` | out, reference, const | — |

`` /Script/ContentBrowserData.ContentBrowserItemLibrary:GetDisplayName ``

## `` ContentBrowserItemLibrary:GetVirtualPath ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — ContentBrowser.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Item `` | `` FContentBrowserItem `` | out, reference, const | — |

`` /Script/ContentBrowserData.ContentBrowserItemLibrary:GetVirtualPath ``

## `` ContentBrowserItemLibrary:IsFile ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ContentBrowser.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Item `` | `` FContentBrowserItem `` | out, reference, const | — |

`` /Script/ContentBrowserData.ContentBrowserItemLibrary:IsFile ``

## `` ContentBrowserItemLibrary:IsFolder ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — ContentBrowser.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Item `` | `` FContentBrowserItem `` | out, reference, const | — |

`` /Script/ContentBrowserData.ContentBrowserItemLibrary:IsFolder ``

## `` ContentBrowserItemPathExtensions:BreakContentBrowserItemPath ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Content Browser.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ItemPath `` | `` FContentBrowserItemPath `` | out, reference, const | — |
| `` VirtualPath `` | `` FName `` | out | — |
| `` InternalPath `` | `` FName `` | out | — |

`` /Script/ContentBrowserData.ContentBrowserItemPathExtensions:BreakContentBrowserItemPath ``

## `` ContentBrowserItemPathExtensions:GetInternalPath ``

Возвращает внутренний путь, если он есть (например, "/PluginA/MyFile").

Результат — `` FName ``.

Категория — Content Browser.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ItemPath `` | `` FContentBrowserItemPath `` | out, reference, const | — |

`` /Script/ContentBrowserData.ContentBrowserItemPathExtensions:GetInternalPath ``

## `` ContentBrowserItemPathExtensions:GetVirtualPath ``

Возвращает виртуальный путь в виде FName (например, "/All/Plugins/PluginA/MyFile").

Результат — `` FName ``.

Категория — Content Browser.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ItemPath `` | `` FContentBrowserItemPath `` | out, reference, const | — |

`` /Script/ContentBrowserData.ContentBrowserItemPathExtensions:GetVirtualPath ``

## `` ContentBrowserItemPathExtensions:MakeContentBrowserItemPath ``

В метаданных движка назначение этой функции не описано.

Результат — `` FContentBrowserItemPath ``.

Категория — Content Browser.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPath `` | `` FName `` | const | — |
| `` InPathType `` | `` EContentBrowserPathType `` | const | — |

`` /Script/ContentBrowserData.ContentBrowserItemPathExtensions:MakeContentBrowserItemPath ``

## `` ContentBrowserItemPathExtensions:SetPath ``

Задать путь для сохранения

Результат — `` void ``.

Категория — Content Browser.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ItemPath `` | `` FContentBrowserItemPath `` | out, reference | — |
| `` InPath `` | `` FName `` | const | — |
| `` InPathType `` | `` EContentBrowserPathType `` | const | — |

`` /Script/ContentBrowserData.ContentBrowserItemPathExtensions:SetPath ``

