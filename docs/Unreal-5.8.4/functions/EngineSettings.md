# EngineSettings

[Все модули](README.md)

## `` GameMapsSettings:GetGameMapsSettings ``

Возвращает настройки локальных карт игры

Результат — `` UGameMapsSettings* ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/EngineSettings.GameMapsSettings:GetGameMapsSettings ``

## `` GameMapsSettings:GetSkipAssigningGamepadToPlayer1 ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/EngineSettings.GameMapsSettings:GetSkipAssigningGamepadToPlayer1 ``

## `` GameMapsSettings:SetSkipAssigningGamepadToPlayer1 ``

Изменить опцию GameMapsSettings "Пропустить назначение геймпада игроку 1"
@param bSkipFirstPlayer              Если установлено, подключенные геймпады будут назначаться только второму и последующим игрокам
@note При изменении это значение сохраняется в локальной конфигурации.

Результат — `` void ``.

Категория — Utilities.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSkipFirstPlayer `` | `` bool `` | — | `` true `` |

`` /Script/EngineSettings.GameMapsSettings:SetSkipAssigningGamepadToPlayer1 ``

