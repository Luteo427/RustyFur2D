#pragma once
#include "Commandlets/Commandlet.h"
#include "AtlasTypesCommandlet.generated.h"

UCLASS()
class UAtlasTypesCommandlet : public UCommandlet {
    GENERATED_BODY()
public:
    virtual int32 Main(const FString& Params) override;
};
