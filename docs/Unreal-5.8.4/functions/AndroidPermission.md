# AndroidPermission

[Все модули](README.md)

## `` AndroidPermissionDynamicDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Permissions `` | `` TArray<FString> `` | out, reference, const | — |
| `` GrantResults `` | `` TArray<bool> `` | out, reference, const | — |

`` /Script/AndroidPermission.AndroidPermissionDynamicDelegate__DelegateSignature ``

## `` AndroidPermissionFunctionLibrary:AcquirePermissions ``

пытается получить разрешения и возвращает одноэлементный объект прокси обратного вызова, содержащий делегат OnPermissionsGranted

Результат — `` UAndroidPermissionCallbackProxy* ``.

Категория — AndroidPermission.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` permissions `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/AndroidPermission.AndroidPermissionFunctionLibrary:AcquirePermissions ``

## `` AndroidPermissionFunctionLibrary:CheckPermission ``

проверить, предоставлено ли разрешение

Результат — `` bool ``.

Категория — AndroidPermission.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` permission `` | `` FString `` | — | — |

`` /Script/AndroidPermission.AndroidPermissionFunctionLibrary:CheckPermission ``

