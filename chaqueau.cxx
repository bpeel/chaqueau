// Chaqueau
// Copyright (C) 2026  Neil Roberts
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.

#include "chaqueau.hxx"
#include "chaqueau.h"

#include <com/sun/star/lang/IllegalArgumentException.hpp>

#include <array>

using namespace rtl;

namespace uk::co::busydoingnothing::chaqueau
{
namespace
{
constexpr const char16_t* CHAQUEAU_SERVICE_NAME = u"uk.co.busydoingnothing.chaqueau.ChaqueauAddIn";

struct FunctionTranslation
{
    const char16_t* displayName;
    const char16_t* description;
    const char16_t* argumentNames;
    const char16_t* argumentDescriptions;
};

struct FunctionData
{
    const char* programmaticName;

    FunctionTranslation english, esperanto, french;
};

const std::array<FunctionData, 12> aFunctionData = { {
    {
        "gameStart",
        {
            u"GAMESTART",
            u"Returns the FEN description of the normal chess starting position.",
            u"",
            u"",
        },
        {
            u"LUDKOMENCO",
            u"Liveras la FEN-an priskribon de la komenco de normala ŝaka ludo.",
            u"",
            u"",
        },
        {
            u"DEBUTJEU",
            u"Renvoie le FEN du début d’une partie normale d’échecs.",
            u"",
            u"",
        },
    },
    {
        "applyPly",
        {
            u"APPLYPLY",
            u"Takes a FEN description and an algebraic move and returns a new FEN with the "
            "ply applied.",
            u"fen|ply",
            u"The state of the board in FEN notation|"
            "The ply to apply in algebraic notation (eg, Nxa3)",
        },
        {
            u"APLIKIMOVON",
            u"Akceptas ludstaton en la formato FEN kaj algebran movon kaj liveras novan FEN "
            "kun la movo aplikita.",
            u"fen|movo",
            u"La stato de la ludo en formato FEN|"
            "La aplikota movo en la albegra formato (ekz. Nxa3)",
        },
        {
            u"APPLIQUERCOUP",
            u"Prend une description FEN du jeu et un coup en format algébrique et renvoie "
            "un nouveau FEN avec le coup appliqué.",
            u"fen|coup",
            u"L’état du jeu en format FEN|"
            "La coup à appliquer en format algébrique (ex: Nxa3)",
        },
    },
    {
        "displayBoard",
        {
            u"DISPLAYBOARD",
            u"Returns a 9×9 matrix which can be used to display the board.",
            u"fen|pov",
            u"The state of the board in FEN notation|"
            "Either \"w\" or \"b\" to specify which way to orient the board",
        },
        {
            u"MONTRITABULON",
            u"Liveras matricon 9×9 kiun oni povas uzi por montri la tabulon.",
            u"fen|vidpunkto",
            u"La stato de la ludo en formato FEN|"
            "Aŭ \"w\" aŭ \"b\" por agordi la orientiĝon de la tabulo",
        },
        {
            u"MONTRERTABLIER",
            u"Renvoie une matrice 9×9 qui peut être utilisée pour montrer l’échiquier.",
            u"fen|pointdevue",
            u"L’état du jeu en format FEN|"
            "Soit \"w\" soit \"b\" pour configurer l’orientation du tablier",
        },
    },
    {
        "gameState",
        {
            u"GAMESTATE",
            u"Returns either \"checkmate\", \"stalemate\" or an empty string depending on the "
            "state of the game.",
            u"fen",
            u"The state of the board in FEN notation",
        },
        {
            u"LUDSTATO",
            u"Liveras \"checkmate\" se estas ŝakmato, \"stalemate\" se estas pato, aŭ vakan ĉenon "
            "aliokaze.",
            u"fen",
            u"La stato de la ludo en formato FEN",
        },
        {
            u"ETATPARTIE",
            u"Renvoie \"checkmate\" s’il y a échec et mat, \"stalemate\" s’il y a pat "
            "ou une chaine vide dans les autres cas.",
            u"fen",
            u"L’état du jeu en format FEN",
        },
    },
    {
        "possibleMoves",
        {
            u"POSSIBLEMOVES",
            u"Returns a matrix of possible moves given a FEN.",
            u"fen",
            u"The state of the board in FEN notation",
        },
        {
            u"EBLAJMOVOJ",
            u"Liveras matricon de eblaj movoj por la donita FEN.",
            u"fen",
            u"La stato de la ludo en formato FEN",
        },
        {
            u"COUPSPOSSIBLES",
            u"Renvoie une matrice de coups possibles pour le FEN donné.",
            u"fen",
            u"L’état du jeu en format FEN",
        },
    },
    {
        "normalizePly",
        {
            u"NORMALIZEPLY",
            u"Takes a FEN description and an algebraic move and returns the same move description "
            "but normalized.",
            u"fen|ply",
            u"The state of the board in FEN notation|"
            "The ply to normalize in algebraic notation (eg, Nxa3)",
        },
        {
            u"NORMALIGIMOVON",
            u"Akceptas ludstaton en la formato FEN kaj algebran movon kaj liveras la saman movon "
            "en normaligita algebra formato.",
            u"fen|movo",
            u"La stato de la ludo en formato FEN|"
            "La normaligota movo en algebra formato (ekz. Nxa3)",
        },
        {
            u"NORMALISERCOUP",
            u"Prend une description FEN du jeu et un coup en format algébrique et renvoie "
            "le même coup en format normalisé.",
            u"fen|coup",
            u"L’état du jeu en format FEN|"
            "La coup à normaliser en format algébrique (ex: Nxa3)",
        },
    },
    {
        "symbolPly",
        {
            u"SYMBOLPLY",
            u"Takes a FEN description and an algebraic move and returns the same move description "
            "with Unicode symbols instead of ASCII.",
            u"fen|ply",
            u"The state of the board in FEN notation|"
            "The ply to normalize and symbolize in algebraic notation (eg, Nxa3)",
        },
        {
            u"SIMBOLMOVO",
            u"Akceptas ludstaton en la formato FEN kaj algebran movon kaj liveras la saman movon "
            "kun unikodaj simboloj anstataŭ ASCII.",
            u"fen|movo",
            u"La stato de la ludo en formato FEN|"
            "La normaligota kaj simboligota movo en algebra formato (ekz. Nxa3)",
        },
        {
            u"COUPSYMBOLE",
            u"Prend une description FEN du jeu et un coup en format algébrique et renvoie "
            "le même coup avec des symboles Unicode au lieu d’ASCII.",
            u"fen|coup",
            u"L’état du jeu en format FEN|"
            "La coup à normaliser et symboliser en format algébrique (ex: Nxa3)",
        },
    },
    {
        "inCheck",
        {
            u"INCHECK",
            u"Returns whether the next player in the given FEN is in check.",
            u"fen",
            u"The state of the board in FEN notation",
        },
        {
            u"ESTASŜAKO",
            u"Kontrolas ĉu estas ŝako por la sekva ludanto en la donita FEN.",
            u"fen",
            u"La stato de la ludo en formato FEN",
        },
        {
            u"ENECHEC",
            u"Renvoie une valeur booléenne indiquant si le prochain joueur est un échec pour "
            "le FEN donné.",
            u"fen",
            u"L’état du jeu en format FEN",
        },
    },
    {
        "nextPlayer",
        {
            u"NEXTPLAYER",
            u"Returns \"w\" or \"b\" to indicate the next player for the given FEN.",
            u"fen",
            u"The state of the board in FEN notation",
        },
        {
            u"SEKVALUDANTO",
            u"Liveras \"w\" se la sekva ludanto estas blanka, aŭ \"b\" se nigra por "
            "la donita FEN.",
            u"fen",
            u"La stato de la ludo en formato FEN",
        },
        {
            u"PROCHAINJOUEUR",
            u"Renvoie \"w\" si le prochain joueur a les blancs, ou \"b\" s’il a les noirs "
            "pour le FEN donné.",
            u"fen",
            u"L’état du jeu en format FEN",
        },
    },
    {
        "moveNum",
        {
            u"MOVENUM",
            u"Returns the current move number in the given FEN.",
            u"fen",
            u"The state of the board in FEN notation",
        },
        {
            u"MOVNUMERO",
            u"Liveras la numeron de la aktuala movo por la donita FEN.",
            u"fen",
            u"La stato de la ludo en formato FEN",
        },
        {
            u"N.COUP",
            u"Renvoie le numéro por coup actuel dans le FEN donné.",
            u"fen",
            u"L’état du jeu en format FEN",
        },
    },
    {
        "halfMoves",
        {
            u"HALFMOVES",
            u"Returns the number of half moves that have been made since the last take or "
            "pawn advance in the given FEN.",
            u"fen",
            u"The state of the board in FEN notation",
        },
        {
            u"DUONMOVOJ",
            u"Liveras la nombron da duonaj movoj kiuj okazis ekde la lasta preno aŭ "
            "antaŭeniro de peono por la donita FEN.",
            u"fen",
            u"La stato de la ludo en formato FEN",
        },
        {
            u"DEMICOUPS",
            u"Renvoie le nombre de demi-coups depuis la dernière prise ou avancée de péon "
            "dans le FEN donné.",
            u"fen",
            u"L’état du jeu en format FEN",
        },
    },
    {
        "pieceScore",
        {
            u"PIECESCORE",
            u"Returns the sum of the piece values for the given player.",
            u"fen|player",
            u"The state of the board in FEN notation|"
            "Either \"w\" or \"b\" to specify the player",
        },
        {
            u"PECVALORO",
            u"Liveras la sumon de la valoroj de la pecoj por la donita ludanto.",
            u"fen|ludanto",
            u"La stato de la ludo en formato FEN|"
            "Aŭ \"w\" aŭ \"b\" por elekti la ludanton",
        },
        {
            u"VALEURPIECES",
            u"Renvoie la somme des valeurs des pièces pour le joueur donnée.",
            u"fen|joueur",
            u"L’état du jeu en format FEN|"
            "Soit \"w\" soit \"b\" pour choisir le joueur",
        },
    },
} };

FunctionTranslation FunctionData::* getTranslationMember(const OUString& sLocale)
{
    if (sLocale == "fr" || sLocale.startsWith("fr-"))
        return &FunctionData::french;
    else if (sLocale == "eo")
        return &FunctionData::esperanto;
    else
        return &FunctionData::english;
}

OUString copyUtf8ToString(const uint8_t* utf8, uintptr_t utf8Len)
{
    rtl_uString* rtlString = nullptr;

    rtl_convertStringToUString(
        &rtlString, reinterpret_cast<const char*>(utf8), utf8Len, RTL_TEXTENCODING_UTF8,
        RTL_TEXTTOUNICODE_FLAGS_UNDEFINED_ERROR | RTL_TEXTTOUNICODE_FLAGS_MBUNDEFINED_ERROR
            | RTL_TEXTTOUNICODE_FLAGS_INVALID_ERROR);

    OUString sResult(rtlString);
    rtl_uString_release(rtlString);

    return sResult;
}

OUString utf8ToString(uint8_t* utf8, uintptr_t utf8Len)
{
    OUString sResult = copyUtf8ToString(utf8, utf8Len);

    chaqueau_free_string(utf8, utf8Len);

    return sResult;
}
}

void SAL_CALL ChaqueauAddIn::initialize(css::uno::Sequence<css::uno::Any> const& args) {}

OUString SAL_CALL ChaqueauAddIn::gameStart()
{
    uint8_t* pResult;
    uintptr_t nResultLen;

    chaqueau_game_start(&pResult, &nResultLen);
    return utf8ToString(pResult, nResultLen);
}

OUString SAL_CALL ChaqueauAddIn::applyPly(const OUString& sFen, const OUString& sPly)
{
    uint8_t* pResult;
    uintptr_t nResultLen;

    switch (chaqueau_apply_ply(sFen.getStr(), sFen.getLength(), sPly.getStr(), sPly.getLength(),
                               &pResult, &nResultLen))
    {
        case ChaqueauResult::OK:
            return utf8ToString(pResult, nResultLen);
        case ChaqueauResult::INVALID_FEN:
            throw css::lang::IllegalArgumentException(OUString("Invalid FEN"),
                                                      static_cast<XWeak*>(this), 1);
        case ChaqueauResult::INVALID_PLY:
            throw css::lang::IllegalArgumentException(OUString("Invalid algebraic notation"),
                                                      static_cast<XWeak*>(this), 2);
    }

    return OUString();
}

css::uno::Sequence<css::uno::Sequence<OUString>>
    SAL_CALL ChaqueauAddIn::displayBoard(const OUString& sFen, const OUString& sPov)
{
    sal_Unicode aBoard[(N_FILES + 1) * (N_RANKS + 1)];

    if (chaqueau_display_board(sFen.getStr(), sFen.getLength(), sPov.getStr(), sPov.getLength(),
                               aBoard)
        != ChaqueauResult::OK)
    {
        throw css::lang::IllegalArgumentException(OUString("Invalid FEN"),
                                                  static_cast<XWeak*>(this), 1);
    }

    css::uno::Sequence<css::uno::Sequence<OUString>> aResult(N_RANKS + 1);

    for (int y = 0; y < N_RANKS + 1; ++y)
    {
        aResult[y].realloc(N_FILES + 1);

        for (int x = 0; x < N_FILES + 1; ++x)
        {
            sal_Unicode ch = aBoard[y * (N_FILES + 1) + x];

            if (ch >= 128)
                aResult[y][x] = OUString(ch) + OUString(u'\xfe0e');
            else
                aResult[y][x] = OUString(ch);
        }
    }

    return aResult;
}

OUString SAL_CALL ChaqueauAddIn::gameState(const OUString& sFen)
{
    uint8_t* pResult;
    uintptr_t nResultLen;

    if (chaqueau_game_state(sFen.getStr(), sFen.getLength(), &pResult, &nResultLen)
        != ChaqueauResult::OK)
    {
        throw css::lang::IllegalArgumentException(OUString("Invalid FEN"),
                                                  static_cast<XWeak*>(this), 1);
    }

    return utf8ToString(pResult, nResultLen);
}

css::uno::Sequence<css::uno::Sequence<OUString>>
    SAL_CALL ChaqueauAddIn::possibleMoves(const OUString& sFen)
{
    size_t nMoves;
    uint8_t* pResult;
    uintptr_t nResultLen;

    if (chaqueau_possible_moves(sFen.getStr(), sFen.getLength(), &nMoves, &pResult, &nResultLen)
        != ChaqueauResult::OK)
    {
        throw css::lang::IllegalArgumentException(OUString("Invalid FEN"),
                                                  static_cast<XWeak*>(this), 1);
    }

    std::u8string_view sResult(reinterpret_cast<char8_t*>(pResult), nResultLen);
    css::uno::Sequence<OUString> aVector(nMoves);

    for (int nPos = 0, i = 0; i < nMoves; ++i)
    {
        int end = sResult.find(' ', nPos);

        if (end == std::u16string_view::npos)
        {
            aVector[i] = copyUtf8ToString(pResult + nPos, nResultLen - nPos);
            break;
        }
        else
        {
            aVector[i] = copyUtf8ToString(pResult + nPos, end - nPos);
        }

        nPos = end + 1;
    }

    chaqueau_free_string(pResult, nResultLen);

    css::uno::Sequence<css::uno::Sequence<OUString>> aMatrix(1);
    aMatrix[0] = aVector;
    return aMatrix;
}

OUString SAL_CALL ChaqueauAddIn::normalizePly(const OUString& sFen, const OUString& sPly)
{
    uint8_t* pResult;
    uintptr_t nResultLen;

    switch (chaqueau_normalize_ply(sFen.getStr(), sFen.getLength(), sPly.getStr(), sPly.getLength(),
                                   &pResult, &nResultLen))
    {
        case ChaqueauResult::OK:
            return utf8ToString(pResult, nResultLen);
        case ChaqueauResult::INVALID_FEN:
            throw css::lang::IllegalArgumentException(OUString("Invalid FEN"),
                                                      static_cast<XWeak*>(this), 1);
        case ChaqueauResult::INVALID_PLY:
            throw css::lang::IllegalArgumentException(OUString("Invalid algebraic notation"),
                                                      static_cast<XWeak*>(this), 2);
    }

    return OUString();
}

OUString SAL_CALL ChaqueauAddIn::symbolPly(const OUString& sFen, const OUString& sPly)
{
    uint8_t* pResult;
    uintptr_t nResultLen;

    switch (chaqueau_symbol_ply(sFen.getStr(), sFen.getLength(), sPly.getStr(), sPly.getLength(),
                                &pResult, &nResultLen))
    {
        case ChaqueauResult::OK:
            return utf8ToString(pResult, nResultLen);
        case ChaqueauResult::INVALID_FEN:
            throw css::lang::IllegalArgumentException(OUString("Invalid FEN"),
                                                      static_cast<XWeak*>(this), 1);
        case ChaqueauResult::INVALID_PLY:
            throw css::lang::IllegalArgumentException(OUString("Invalid algebraic notation"),
                                                      static_cast<XWeak*>(this), 2);
    }

    return OUString();
}

sal_Int32 SAL_CALL ChaqueauAddIn::inCheck(const rtl::OUString& sFen)
{
    bool bResult;

    if (chaqueau_in_check(sFen.getStr(), sFen.getLength(), &bResult) != ChaqueauResult::OK)
    {
        throw css::lang::IllegalArgumentException(OUString("Invalid FEN"),
                                                  static_cast<XWeak*>(this), 1);
    }

    return bResult;
}

OUString SAL_CALL ChaqueauAddIn::nextPlayer(const rtl::OUString& sFen)
{
    uint8_t nResult;

    if (chaqueau_next_player(sFen.getStr(), sFen.getLength(), &nResult) != ChaqueauResult::OK)
    {
        throw css::lang::IllegalArgumentException(OUString("Invalid FEN"),
                                                  static_cast<XWeak*>(this), 1);
    }

    return nResult ? OUString("b") : OUString("w");
}

sal_Int32 SAL_CALL ChaqueauAddIn::moveNum(const rtl::OUString& sFen)
{
    uint16_t nResult;

    if (chaqueau_move_num(sFen.getStr(), sFen.getLength(), &nResult) != ChaqueauResult::OK)
    {
        throw css::lang::IllegalArgumentException(OUString("Invalid FEN"),
                                                  static_cast<XWeak*>(this), 1);
    }

    return nResult;
}

sal_Int32 SAL_CALL ChaqueauAddIn::halfMoves(const rtl::OUString& sFen)
{
    uint16_t nResult;

    if (chaqueau_half_moves(sFen.getStr(), sFen.getLength(), &nResult) != ChaqueauResult::OK)
    {
        throw css::lang::IllegalArgumentException(OUString("Invalid FEN"),
                                                  static_cast<XWeak*>(this), 1);
    }

    return nResult;
}

sal_Int32 SAL_CALL ChaqueauAddIn::pieceScore(const OUString& sFen, const OUString& sPlayer)
{
    uint16_t nScore;

    if (chaqueau_piece_score(sFen.getStr(), sFen.getLength(), sPlayer.getStr(), sPlayer.getLength(),
                             &nScore)
        != ChaqueauResult::OK)
    {
        throw css::lang::IllegalArgumentException(OUString("Invalid FEN"),
                                                  static_cast<XWeak*>(this), 1);
    }

    return nScore;
}

OUString SAL_CALL ChaqueauAddIn::getServiceName()
{
    return OUString(reinterpret_cast<const sal_Unicode*>(CHAQUEAU_SERVICE_NAME));
}

void SAL_CALL ChaqueauAddIn::setLocale(const css::lang::Locale& eLocale) { m_aLocale = eLocale; }

css::lang::Locale SAL_CALL ChaqueauAddIn::getLocale() { return m_aLocale; }

OUString SAL_CALL ChaqueauAddIn::getProgrammaticFuntionName(const OUString& aDisplayName)
{
    FunctionTranslation FunctionData::* pMember = getTranslationMember(m_aLocale.Language);

    for (const auto& rFunction : aFunctionData)
    {
        if (aDisplayName == reinterpret_cast<const sal_Unicode*>((rFunction.*pMember).displayName))
        {
            return OUString(rFunction.programmaticName, strlen(rFunction.programmaticName),
                            RTL_TEXTENCODING_ASCII_US);
        }
    }

    throw css::lang::IllegalArgumentException(OUString("Invalid display name"),
                                              static_cast<XWeak*>(this), 1);
}

OUString SAL_CALL ChaqueauAddIn::getDisplayFunctionName(const OUString& aProgrammaticName)
{
    for (const auto& rFunction : aFunctionData)
    {
        if (aProgrammaticName.equalsAscii(rFunction.programmaticName))
        {
            FunctionTranslation FunctionData::* pMember = getTranslationMember(m_aLocale.Language);
            return reinterpret_cast<const sal_Unicode*>((rFunction.*pMember).displayName);
        }
    }

    throw css::lang::IllegalArgumentException(OUString("Invalid function name"),
                                              static_cast<XWeak*>(this), 1);
}

OUString SAL_CALL ChaqueauAddIn::getFunctionDescription(const OUString& aProgrammaticName)
{
    for (const auto& rFunction : aFunctionData)
    {
        if (aProgrammaticName.equalsAscii(rFunction.programmaticName))
        {
            FunctionTranslation FunctionData::* pMember = getTranslationMember(m_aLocale.Language);
            return reinterpret_cast<const sal_Unicode*>((rFunction.*pMember).description);
        }
    }

    throw css::lang::IllegalArgumentException(OUString("Invalid function name"),
                                              static_cast<XWeak*>(this), 1);
}

OUString SAL_CALL ChaqueauAddIn::getDisplayArgumentName(const OUString& aProgrammaticName,
                                                        sal_Int32 nArgument)
{
    for (const auto& rFunction : aFunctionData)
    {
        if (aProgrammaticName.equalsAscii(rFunction.programmaticName))
        {
            FunctionTranslation FunctionData::* pMember = getTranslationMember(m_aLocale.Language);
            return getIndexedTranslation((rFunction.*pMember).argumentNames, nArgument);
        }
    }

    throw css::lang::IllegalArgumentException(OUString("Invalid function name"),
                                              static_cast<XWeak*>(this), 1);
}

OUString SAL_CALL ChaqueauAddIn::getArgumentDescription(const OUString& aProgrammaticName,
                                                        sal_Int32 nArgument)
{
    for (const auto& rFunction : aFunctionData)
    {
        if (aProgrammaticName.equalsAscii(rFunction.programmaticName))
        {
            FunctionTranslation FunctionData::* pMember = getTranslationMember(m_aLocale.Language);
            return getIndexedTranslation((rFunction.*pMember).argumentDescriptions, nArgument);
        }
    }

    throw css::lang::IllegalArgumentException(OUString("Invalid function name"),
                                              static_cast<XWeak*>(this), 1);
}

OUString SAL_CALL ChaqueauAddIn::getProgrammaticCategoryName(const OUString&)
{
    return OUString("Add-In");
}

OUString SAL_CALL ChaqueauAddIn::getDisplayCategoryName(const OUString&)
{
    return OUString("Add-In");
}

css::uno::Sequence<css::sheet::LocalizedName>
    SAL_CALL ChaqueauAddIn::getCompatibilityNames(const rtl::OUString& aProgrammaticFunctionName)
{
    return css::uno::Sequence<css::sheet::LocalizedName>();
}

OUString SAL_CALL ChaqueauAddIn::getImplementationName() { return getImplementationNameStatic(); }

sal_Bool SAL_CALL ChaqueauAddIn::supportsService(OUString const& serviceName)
{
    for (const auto& supportedService : getSupportedServiceNamesStatic())
    {
        if (supportedService == serviceName)
            return true;
    }

    return false;
}

css::uno::Sequence<OUString> SAL_CALL ChaqueauAddIn::getSupportedServiceNames()
{
    return getSupportedServiceNamesStatic();
}

OUString ChaqueauAddIn::getImplementationNameStatic()
{
    return OUString("uk.co.busydoingnothing.chaqueau.ChaqueauAddIn");
}

css::uno::Sequence<OUString> ChaqueauAddIn::getSupportedServiceNamesStatic()
{
    css::uno::Sequence<OUString> names(2);
    names[0] = "com.sun.star.sheet.AddIn";
    names[1] = reinterpret_cast<const sal_Unicode*>(CHAQUEAU_SERVICE_NAME);
    return names;
}

css::uno::Reference<css::uno::XInterface>
ChaqueauAddIn::create(const css::uno::Reference<css::uno::XComponentContext>&)
{
    return static_cast<css::lang::XTypeProvider*>(new ChaqueauAddIn);
}

OUString ChaqueauAddIn::getIndexedTranslation(const char16_t* sTranslations, sal_Int32 nArgument)
{
    const char16_t* pEnd = sTranslations;

    while (*pEnd != 0)
        ++pEnd;

    while (nArgument-- > 0)
    {
        auto end = std::find(sTranslations, pEnd, u'|');

        if (end == pEnd)
        {
            throw css::lang::IllegalArgumentException(OUString("Invalid argument index"),
                                                      static_cast<XWeak*>(this), 2);
        }

        sTranslations = end + 1;
    }

    auto end = std::find(sTranslations, pEnd, u'|');
    return OUString(reinterpret_cast<const sal_Unicode*>(sTranslations), end - sTranslations);
}
}
