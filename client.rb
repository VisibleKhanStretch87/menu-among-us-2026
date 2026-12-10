# frozen_string_literal: true

module Menu
  BUILD = 'gzbr-b4a61b'
  SCORES = { "core" => 6, "utils" => 4, "misc" => 5 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 3 }.keys.sort
  end
end

puts Menu::BUILD if $PROGRAM_NAME == __FILE__
# keac-34e1
