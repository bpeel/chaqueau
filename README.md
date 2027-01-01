# Chaqueau

Chaqueau is a LibreOffice extension for Calc that adds some additional functions for spreadsheet formulas to manipulate chess games in FEN format and moves in algebraic notation.

## Building

Make sure you have the LibreOffice SDK installed. On Fedora this is in the `libreoffice-sdk` package. If you’re building LibreOffice from source make sure you have the `--enable-odk` in your `autogen.input`.

There should be a script called `setsdkenv_unix`. On Fedora this is installed in `/usr/lib64/libreoffice/sdk`. If you haven’t already, run the script and answer all of the configuration questions. This will create another script in your home directory which should be something like `~/libreoffice26.2_sdk/yourhostname/setsdkenv_unix.sh`. Source the script into your current shell environment like this:

```bash
source "$HOME/$(cd ~ && ls -d libreoffice??.?_sdk -t | head -n 1)/$HOSTNAME/setsdkenv_unix.sh"
```

You will also need to have a rust compiler installed.

Now you should be able to build the extension by just running `make`. This should also magically install the extension onto your LibreOffice installation.

## Using

Once the extension is installed you can use the following additional functions in Calc:

### GAMESTART()

Returns the FEN notation for the start of a normal game of chess.

### APPLYPLY(fen, ply)

Returns the FEN notation after the given move in algebraic notation is applied to the given game. For example, `APPLYPLY(GAMESTART(), "e4")` returns the state of the game after white’s first move moves the king’s pawn forward two spaces.

### DISPLAYBOARD(fen, pov)

Returns a matrix that can be used to display the given FEN in the spreadsheet. `pov` should be either “w” or “b” to determine which player should be at the bottom of the board. The matrix includes letters and numbers at the side and bottom of the board to help decipher the algebraic notation. For example, `DISPLAYBOARD(GAMESTART(), "w")` looks like this:

```
8︎	♜︎	♞︎	♝︎	♛︎	♚︎	♝︎	♞︎	♜︎
7︎	♟︎	♟︎	♟︎	♟︎	♟︎	♟︎	♟︎	♟︎
6︎	 ︎	 ︎	 ︎	 ︎	 ︎	 ︎	 ︎	 ︎
5︎	 ︎	 ︎	 ︎	 ︎	 ︎	 ︎	 ︎	 ︎
4︎	 ︎	 ︎	 ︎	 ︎	 ︎	 ︎	 ︎	 ︎
3︎	 ︎	 ︎	 ︎	 ︎	 ︎	 ︎	 ︎	 ︎
2︎	♙︎	♙︎	♙︎	♙︎	♙︎	♙︎	♙︎	♙︎
1︎	♖︎	♘︎	♗︎	♕︎	♔︎	♗︎	♘︎	♖︎
 ︎	a︎	b︎	c︎	d︎	e︎	f︎	g︎	h︎
```

After entering the formula, be sure to press Ctrl+Shift+Enter so that Calc will spill the matrix into the neighbouring cells. Otherwise it will only display the first value in the matrix.

### GAMESTATE(fen)

Returns either `"checkmate"`, `"stalemate"` or an empty string depending on the state of the game.

### POSSIBLEMOVES(fen)

Returns a matrix with one row and a variable number of columns containing the list of all possible moves for the next player in the given FEN. For example, to retrieve the FEN for a random first move you could use the following formula:

```
=LET(moves;POSSIBLEMOVES(GAMESTART());INDEX(moves;1;FLOOR(RAND()*COLUMNS(moves))+1))
```

### NORMALIZEPLY(fen, ply)

Given a game state in FEN format and a move in algebraic format, returns the same move in a normalised algebraic format. For example it might remove redundant rank and files for the starting position of the piece, add an “x” if the piece is taking another one, or add a “+” if the move puts the other player in check.

### SYMBOLPLY(fen, ply)

Performs the same operation as the NORMALIZEPLY function but uses Unicode symbols for the pieces instead of ASCII letters.

### INCHECK(fen)

Returns a boolean value indicating whether the next player is in check.

### NEXTPLAYER(fen)

Returns either `"w"` or `"b"` to indicate the next player.

### MOVENUM(fen)

Returns the number of the move that is currently being played.

### HALFMOVES(fen)

Returns the number of half moves that have been played since the last time a piece was taken or a pawn was moved. This can be used to check for the fifty-move rule.

### PIECESCORE(fen, player)

Returns the sum of the piece values for the given player. Uses the standard values of 1 for a pawn, 3 for knights and bishops, 5 for a rook and 9 for a queen.

## Translation

If the user interface of your LibreOffice is configured to display in French or Esperanto the names of the functions will be translated as follows:

|Function|Esperanto|French|
|-|-|-|
|GAMESTART|LUDKOMENCO|DEBUTJEU|
|APPLYPLY|APLIKIMOVON|APPLIQUERCOUP|
|DISPLAYBOARD|MONTRITABULON|MONTRERTABLIER|
|GAMESTATE|LUDSTATO|ETATPARTIE|
|POSSIBLEMOVES|EBLAJMOVOJ|COUPSPOSSIBLES|
|NORMALIZEPLY|NORMALIGIMOVON|NORMALISERCOUP|
|SYMBOLPLY|SIMBOLMOVO|COUPSYMBOLE|
|INCHECK|ESTASŜAKO|ENECHEC|
|NEXTPLAYER|SEKVALUDANTO|PROCHAINJOUEUR|
|MOVENUM|MOVNUMERO|N.COUP|
|HALFMOVES|DUONMOVOJ|DEMICOUPS|
|PIECESCORE|PECVALORO|VALEURPIECES|
