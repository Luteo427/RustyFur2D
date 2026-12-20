# VPUtilitiesEditor

[Все модули](README.md)

## `` VPUtilitiesEditorBlueprintLibrary:GetDefaultOSCServer ``

Получить сервер OSC по умолчанию.

`` /Script/VPUtilitiesEditor.VPUtilitiesEditorBlueprintLibrary:GetDefaultOSCServer ``

## `` VPUtilitiesEditorBlueprintLibrary:ImportSnapshotTexture ``

Импортирует файл изображения в папку VirtualProduction/Snapshots/

`` /Script/VPUtilitiesEditor.VPUtilitiesEditorBlueprintLibrary:ImportSnapshotTexture ``

## `` VPUtilitiesEditorBlueprintLibrary:SpawnVPEditorTickableActor ``

Создать выбираемого актора виртуального производства, доступного только в редакторе
@note Акторы, основанные на непереходном параметре AVPEditorTickableActorBase, будут сохранены на уровне.
@note Непереходность также означает, что происходящие на них транзакции будут копироваться на другие подключённые многопользовательские компьютеры

`` /Script/VPUtilitiesEditor.VPUtilitiesEditorBlueprintLibrary:SpawnVPEditorTickableActor ``

## `` VPUtilitiesEditorBlueprintLibrary:SpawnVPTransientEditorTickableActor ``

Создать выбираемого переходного актора виртуального производства, доступного только в редакторе
@note Акторы, основанные на переходном параметре AVPTransientEditorTickableActorBase, НЕ будут сохранены на уровне.
@note Переходность также означает, что происходящие на них транзакции будут копироваться на другие подключённые многопользовательские компьютеры

`` /Script/VPUtilitiesEditor.VPUtilitiesEditorBlueprintLibrary:SpawnVPTransientEditorTickableActor ``

## `` VRTool:GetInputComponent ``

Возвращает текущее значение InputComponent для этого актора утилиты. Принимает значение NULL, если для bReceivesEditorInput не установлено значение true.

`` /Script/VPUtilitiesEditor.VRTool:GetInputComponent ``

