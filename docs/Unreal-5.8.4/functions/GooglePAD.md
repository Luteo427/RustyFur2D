# GooglePAD

[Все модули](README.md)

## `` GooglePADFunctionLibrary:CancelDownload ``

Отменить загрузку набора пакетов ресурсов

Результат — `` EGooglePADErrorCode ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPacks `` | `` TArray<FString> `` | const | — |

`` /Script/GooglePAD.GooglePADFunctionLibrary:CancelDownload ``

## `` GooglePADFunctionLibrary:GetAssetPackLocation ``

Получить дескриптор местоположения запрошенного пакета ресурсов (освободить по завершении)

Результат — `` EGooglePADErrorCode ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FString `` | — | — |
| `` Location `` | `` int32 `` | out | — |

`` /Script/GooglePAD.GooglePADFunctionLibrary:GetAssetPackLocation ``

## `` GooglePADFunctionLibrary:GetAssetsPath ``

Получить путь к ресурсу из расположения

Результат — `` FString ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Location `` | `` int32 `` | const | — |

`` /Script/GooglePAD.GooglePADFunctionLibrary:GetAssetsPath ``

## `` GooglePADFunctionLibrary:GetBytesDownloaded ``

Получить количество байтов, загруженных из состояния загрузки

Результат — `` int32 ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` State `` | `` int32 `` | const | — |

`` /Script/GooglePAD.GooglePADFunctionLibrary:GetBytesDownloaded ``

## `` GooglePADFunctionLibrary:GetDownloadState ``

Получить дескриптор состояния загрузки запрошенного пакета ресурсов (освободить по завершении)

Результат — `` EGooglePADErrorCode ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FString `` | — | — |
| `` State `` | `` int32 `` | out | — |

`` /Script/GooglePAD.GooglePADFunctionLibrary:GetDownloadState ``

## `` GooglePADFunctionLibrary:GetDownloadStatus ``

Получить статус загрузки из состояния загрузки

Результат — `` EGooglePADDownloadStatus ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` State `` | `` int32 `` | const | — |

`` /Script/GooglePAD.GooglePADFunctionLibrary:GetDownloadStatus ``

## `` GooglePADFunctionLibrary:GetShowCellularDataConfirmationStatus ``

Получить статус диалогового окна подтверждения мобильных данных (УСТАРЕЛО)

Результат — `` EGooglePADErrorCode ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Status `` | `` EGooglePADCellularDataConfirmStatus `` | out | — |

`` /Script/GooglePAD.GooglePADFunctionLibrary:GetShowCellularDataConfirmationStatus ``

## `` GooglePADFunctionLibrary:GetShowConfirmationDialogStatus ``

Получает статус запросов диалогового окна подтверждения

Результат — `` EGooglePADErrorCode ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Status `` | `` EGooglePADConfirmationDialogStatus `` | out | — |

`` /Script/GooglePAD.GooglePADFunctionLibrary:GetShowConfirmationDialogStatus ``

## `` GooglePADFunctionLibrary:GetStorageMethod ``

Получить способ хранения из расположения

Результат — `` EGooglePADStorageMethod ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Location `` | `` int32 `` | const | — |

`` /Script/GooglePAD.GooglePADFunctionLibrary:GetStorageMethod ``

## `` GooglePADFunctionLibrary:GetTotalBytesToDownload ``

Получить общее количество загружаемых байтов из состояния загрузки

Результат — `` int32 ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` State `` | `` int32 `` | const | — |

`` /Script/GooglePAD.GooglePADFunctionLibrary:GetTotalBytesToDownload ``

## `` GooglePADFunctionLibrary:ReleaseAssetPackLocation ``

Высвободить ресурсы расположения

Результат — `` void ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Location `` | `` int32 `` | const | — |

`` /Script/GooglePAD.GooglePADFunctionLibrary:ReleaseAssetPackLocation ``

## `` GooglePADFunctionLibrary:ReleaseDownloadState ``

Освободить ресурсы состояния загрузки

Результат — `` void ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` State `` | `` int32 `` | const | — |

`` /Script/GooglePAD.GooglePADFunctionLibrary:ReleaseDownloadState ``

## `` GooglePADFunctionLibrary:RequestDownload ``

Запросить загрузку набора пакетов ресурсов

Результат — `` EGooglePADErrorCode ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPacks `` | `` TArray<FString> `` | const | — |

`` /Script/GooglePAD.GooglePADFunctionLibrary:RequestDownload ``

## `` GooglePADFunctionLibrary:RequestInfo ``

Запрос информации о наборе пакетов ресурсов

Результат — `` EGooglePADErrorCode ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPacks `` | `` TArray<FString> `` | const | — |

`` /Script/GooglePAD.GooglePADFunctionLibrary:RequestInfo ``

## `` GooglePADFunctionLibrary:RequestRemoval ``

Запросить удаление пакета ресурсов

Результат — `` EGooglePADErrorCode ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FString `` | — | — |

`` /Script/GooglePAD.GooglePADFunctionLibrary:RequestRemoval ``

## `` GooglePADFunctionLibrary:ShowCellularDataConfirmation ``

Показать диалоговое окно подтверждения, запрашивающее загрузку данных по сети сотовой связи (УСТАРЕЛО)

Результат — `` EGooglePADErrorCode ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/GooglePAD.GooglePADFunctionLibrary:ShowCellularDataConfirmation ``

## `` GooglePADFunctionLibrary:ShowConfirmationDialog ``

Показать диалоговое окно подтверждения для запуска загрузки всех пакетов ресурсов в состоянии REQUIRES_USER_CONFIRMATION или WAITING_FOR_WIFI.

Результат — `` EGooglePADErrorCode ``.

Категория — GooglePAD.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/GooglePAD.GooglePADFunctionLibrary:ShowConfirmationDialog ``

