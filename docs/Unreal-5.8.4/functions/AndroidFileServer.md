# AndroidFileServer

[Все модули](README.md)

## `` AndroidFileServerBPLibrary:IsFileServerRunning ``

Убедитесь, что Android FileServer работает

Результат — `` TEnumAsByte<EAFSActiveType::Type> ``.

Категория — AndroidFileServer.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/AndroidFileServer.AndroidFileServerBPLibrary:IsFileServerRunning ``

## `` AndroidFileServerBPLibrary:StartFileServer ``

Запрос запуска Android FileServer

Результат — `` bool ``.

Категория — AndroidFileServer.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bUSB `` | `` bool `` | — | `` true `` |
| `` bNetwork `` | `` bool `` | — | `` false `` |
| `` Port `` | `` int32 `` | — | `` 57099 `` |

`` /Script/AndroidFileServer.AndroidFileServerBPLibrary:StartFileServer ``

## `` AndroidFileServerBPLibrary:StopFileServer ``

Запрос завершения работы Android FileServer

Результат — `` bool ``.

Категория — AndroidFileServer.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bUSB `` | `` bool `` | — | `` true `` |
| `` bNetwork `` | `` bool `` | — | `` true `` |

`` /Script/AndroidFileServer.AndroidFileServerBPLibrary:StopFileServer ``

