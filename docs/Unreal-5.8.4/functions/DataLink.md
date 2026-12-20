# DataLink

[Все модули](README.md)

## `` DataLinkExecutorObject:IsRunning ``

Возвращает информацию о том, происходит ли в данный момент реализация связи данных

`` /Script/DataLink.DataLinkExecutorObject:IsRunning ``

## `` DataLinkExecutorObject:Run ``

Выполняет экземпляр связи данных, останавливая имеющийся процесс реализации (если имеется)

`` /Script/DataLink.DataLinkExecutorObject:Run ``

## `` DataLinkExecutorObject:Stop ``

Останавливает реализацию связи данных (если активна)

`` /Script/DataLink.DataLinkExecutorObject:Stop ``

## `` DataLinkProcessorBlueprint:Finalize ``

Вызывается в конце выполнения графа связи данных

`` /Script/DataLink.DataLinkProcessorBlueprint:Finalize ``

## `` DataLinkProcessorBlueprint:Initialize ``

Вызывается в начале выполнения графа связи данных, до запуска любого узла связи данных

`` /Script/DataLink.DataLinkProcessorBlueprint:Initialize ``

## `` DataLinkProcessorBlueprint:ProcessOutput ``

Вызывается, когда в реализации связи данных готовы выходные данные

`` /Script/DataLink.DataLinkProcessorBlueprint:ProcessOutput ``

## `` DataLinkScriptNode:Fail ``

Вызывается для неуспешного выполнения

`` /Script/DataLink.DataLinkScriptNode:Fail ``

## `` DataLinkScriptNode:GetInputData ``

Получает входные данные в виде экземпляра структуры

`` /Script/DataLink.DataLinkScriptNode:GetInputData ``

## `` DataLinkScriptNode:GetInputDataWildcard ``

Получает входные данные в виде подстановочных символов

`` /Script/DataLink.DataLinkScriptNode:GetInputDataWildcard ``

## `` DataLinkScriptNode:Succeed ``

Вызывается для перехода к следующему узлу для выполнения (или завершения, если это последний узел), предоставляя данные вывода как экземпляр структуры
Задайте для параметра "Сохраняемое выполнение" значение true, чтобы граф не завершался, а продолжал передавать данные.

`` /Script/DataLink.DataLinkScriptNode:Succeed ``

## `` DataLinkScriptNode:SucceedWildcard ``

Вызывается для перехода к следующему узлу для выполнения (или завершения, если это последний узел), предоставляя данные вывода как подстановочный элемент

`` /Script/DataLink.DataLinkScriptNode:SucceedWildcard ``

