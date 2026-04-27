-- uart_rx.vhd
-- Conditional analysis demo: tool-specific and sim-specific blocks.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity uart_rx is
    generic (
        CLK_HZ   : integer := 100_000_000;
        BAUD     : integer := 115_200
    );
    port (
        clk      : in  std_logic;
        rst      : in  std_logic;
        rx       : in  std_logic;
        data_out : out std_logic_vector(7 downto 0);
        valid    : out std_logic
    );
end entity;

architecture rtl of uart_rx is

    constant BIT_TICKS : integer := CLK_HZ / BAUD;

--?if TOOL = "ghdl" then
    -- GHDL: use a plain signal for the shift register (2008-compatible)
    signal shift_reg : std_logic_vector(7 downto 0) := (others => '0');
--?elsif TOOL = "vivado" then
    -- Vivado: SRL attribute hint for better packing
    signal shift_reg : std_logic_vector(7 downto 0) := (others => '0');
    attribute SRL_STYLE : string;
    attribute SRL_STYLE of shift_reg : signal is "register";
--?elsif TOOL = "quartus" then
    -- Quartus: use a logic array
    signal shift_reg : std_logic_vector(7 downto 0) := (others => '0');
    attribute preserve : boolean;
    attribute preserve of shift_reg : signal is true;
--?else
    -- Fallback for unknown tools
    signal shift_reg : std_logic_vector(7 downto 0) := (others => '0');
--?end if

    signal tick_ctr  : integer range 0 to BIT_TICKS - 1 := 0;
    signal bit_ctr   : integer range 0 to 9 := 0;

--?if SIM = "1" then
    -- Simulation-only: expose internals for waveform inspection
    signal dbg_tick  : integer range 0 to BIT_TICKS - 1 := 0;
    signal dbg_bit   : integer range 0 to 9 := 0;
--?end if

begin

--?if SIM = "1" then
    dbg_tick <= tick_ctr;
    dbg_bit  <= bit_ctr;
--?end if

    process(clk) is
    begin
        if rising_edge(clk) then
            if rst = '1' then
                tick_ctr  <= 0;
                bit_ctr   <= 0;
                valid     <= '0';
                data_out  <= (others => '0');
            else
                valid <= '0';
                if tick_ctr = BIT_TICKS - 1 then
                    tick_ctr <= 0;
                    shift_reg <= rx & shift_reg(7 downto 1);
                    if bit_ctr = 9 then
                        bit_ctr  <= 0;
                        data_out <= shift_reg;
                        valid    <= '1';
                    else
                        bit_ctr <= bit_ctr + 1;
                    end if;
                else
                    tick_ctr <= tick_ctr + 1;
                end if;
            end if;
        end if;
    end process;

end architecture;
